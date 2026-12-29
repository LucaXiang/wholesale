//! Send a single RAW job. A successful spool is not confirmation from the paper sensor.
#[cfg(not(windows))]
pub fn queues() -> Result<Vec<String>, String> {
    let out = std::process::Command::new("/usr/bin/lpstat")
        .env("LC_ALL", "C")
        .arg("-e")
        .output()
        .map_err(|_| "无法读取 CUPS 队列")?;
    if !out.status.success() {
        return Err("无法读取打印队列，请检查 CUPS 服务".into());
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect())
}
#[cfg(not(windows))]
pub fn dispatch(queue: &str, bytes: &[u8]) -> Result<(), String> {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };
    let mut process = Command::new("/usr/bin/lp")
        .args(["-d", queue, "-o", "raw", "-t", "Crab Retail"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "无法启动 CUPS")?;
    let written = process
        .stdin
        .take()
        .ok_or("打印管道不可用")?
        .write_all(bytes);
    let result = process.wait();
    if written.is_err() || !result.is_ok_and(|s| s.success()) {
        return Err("打印队列未确认，请核对是否出纸再补打".into());
    }
    Ok(())
}
#[cfg(windows)]
pub use win::{dispatch, queues};
#[cfg(windows)]
mod win {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Graphics::Printing::*;
    pub fn queues() -> Result<Vec<String>, String> {
        // Level 4 returns names and local attributes without contacting remote print servers.
        let flags = PRINTER_ENUM_LOCAL | PRINTER_ENUM_CONNECTIONS;
        let (mut length, mut count) = (0, 0);
        // SAFETY: the first call measures the buffer. The second uses aligned storage.
        unsafe {
            EnumPrintersW(flags, null(), 4, null_mut(), 0, &mut length, &mut count);
            if length == 0 {
                return Ok(vec![]);
            }
            let mut buf = vec![0usize; (length as usize).div_ceil(size_of::<usize>())];
            if EnumPrintersW(
                flags,
                null(),
                4,
                buf.as_mut_ptr().cast(),
                length,
                &mut length,
                &mut count,
            ) == 0
            {
                return Err("无法读取 Windows 打印队列".into());
            }
            let printers =
                std::slice::from_raw_parts(buf.as_ptr().cast::<PRINTER_INFO_4W>(), count as usize);
            let mut names = vec![];
            for p in printers {
                if p.pPrinterName.is_null() {
                    continue;
                }
                let mut len = 0;
                while *p.pPrinterName.add(len) != 0 {
                    len += 1
                }
                names.push(String::from_utf16_lossy(std::slice::from_raw_parts(
                    p.pPrinterName,
                    len,
                )));
            }
            Ok(names)
        }
    }
    pub fn dispatch(queue: &str, bytes: &[u8]) -> Result<(), String> {
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<_>>();
        let name = wide(queue);
        let mut title = wide("Crab Retail");
        let mut kind = wide("RAW");
        let doc = DOC_INFO_1W {
            pDocName: title.as_mut_ptr(),
            pOutputFile: null_mut(),
            pDatatype: kind.as_mut_ptr(),
        };
        let mut handle = PRINTER_HANDLE::default();
        let mut written = 0;
        // SAFETY: NUL-terminated buffers live until ClosePrinter. Each opened handle is closed once.
        unsafe {
            if OpenPrinterW(name.as_ptr(), &mut handle, null()) == 0 {
                return Err("无法打开打印机".into());
            }
            let started = StartDocPrinterW(handle, 1, &doc) != 0;
            let sent = started
                && StartPagePrinter(handle) != 0
                && WritePrinter(
                    handle,
                    bytes.as_ptr().cast(),
                    bytes.len() as u32,
                    &mut written,
                ) != 0
                && written as usize == bytes.len()
                && EndPagePrinter(handle) != 0
                && EndDocPrinter(handle) != 0;
            if started && !sent {
                AbortPrinter(handle);
            }
            ClosePrinter(handle);
            if !sent {
                return Err("打印队列未确认，请核对是否出纸再补打".into());
            }
        }
        Ok(())
    }
}
