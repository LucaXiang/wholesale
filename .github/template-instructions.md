# 📋 将项目设置为 GitHub 模板

## 在 GitHub 上设置

1. 推送项目到 GitHub：
   ```bash
   git add .
   git commit -m "feat: 完整的项目模板"
   git push origin main
   ```

2. 在 GitHub 仓库页面：
   - 点击 `Settings`（设置）
   - 找到 `Template repository` 部分
   - 勾选 ✅ `Template repository`
   - 保存

3. 完成！现在别人可以：
   - 点击仓库页面的 `Use this template` 按钮
   - 快速创建基于你模板的新项目

## 模板特性

当别人使用模板时，会得到：
- ✅ 完整的项目结构
- ✅ 所有配置文件
- ✅ 开发脚本和工具
- ✅ 完整的文档
- ✅ 基础设施代码
- ❌ 不包含 git 历史（全新的仓库）

## 更新模板

当你更新模板时：
1. 提交并推送到原模板仓库
2. 已创建的项目**不会**自动更新
3. 需要用户手动同步更新（使用 git）

## 推荐的仓库描述

```
🚀 Tauri + Svelte 5 + Rust Axum + PostgreSQL 项目模板

完整的桌面/Web 应用开发框架，包含：
✅ JWT 认证和 RBAC 权限系统
✅ 结构化日志和错误处理
✅ 多种开发模式（快速 HMR）
✅ 完整的基础设施和文档

点击 "Use this template" 开始使用！
```

## 推荐的 Topics (标签)

在 Settings → About 添加：

- `tauri`
- `svelte`
- `rust`
- `postgresql`
- `template`
- `starter`
- `boilerplate`
- `desktop-app`
- `web-app`
- `fullstack`
- `typescript`
- `axum`

这样更容易被搜索到！
