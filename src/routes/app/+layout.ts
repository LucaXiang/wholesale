import { redirect } from '@sveltejs/kit';
import { get } from 'svelte/store';
import { auth, hasPermission } from '$lib/auth/auth';
import { defaultAppHref, appRouteTitles, type AppNavKey } from '$lib/navigation/app-nav';
import type { LayoutLoad } from './$types';

export const ssr = false; // 禁用 SSR，这是 SPA 应用
export const prerender = false;

export const load: LayoutLoad = ({ url }) => {
  const authState = get(auth);
  const { isLoggedIn, permissions } = authState;

  // 检查登录状态
  if (!isLoggedIn) {
    // 保存当前 URL 作为重定向目标
    const redirectTo = encodeURIComponent(url.pathname + url.search);
    throw redirect(307, `/login?redirect=${redirectTo}`);
  }

  // 检查权限
  const pathParts = url.pathname.split('/');
  if (pathParts.length >= 3 && pathParts[1] === 'app') {
    const key = pathParts[2] as AppNavKey;

    // 路由需要对应资源的读权限
    // 例如：/app/categories 需要 categories:read 权限
    const requiredPermission = `${key}:read`;

    // 使用统一的权限检查函数
    if (!hasPermission(requiredPermission, permissions) && url.pathname !== defaultAppHref) {
      // 权限不足，重定向到默认页面
      throw redirect(307, defaultAppHref);
    }
  }

  return {
    isLoggedIn,
    permissions
  };
};
