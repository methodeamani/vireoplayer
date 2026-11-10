import { createRouter, createWebHashHistory } from 'vue-router'
import MainLayout from '@/layouts/MainLayout.vue'

const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    {
      path: '/',
      component: MainLayout,
      children: [
        { path: '', name: 'home', component: () => import('@/pages/HomePage.vue') },
        { path: 'player', name: 'player', component: () => import('@/pages/PlayerPage.vue') },
        { path: 'library', name: 'library', component: () => import('@/pages/LibraryPage.vue') },
        { path: 'playlists', name: 'playlists', component: () => import('@/pages/PlaylistsPage.vue') },
        { path: 'streaming', name: 'streaming', component: () => import('@/pages/StreamingPage.vue') },
        { path: 'live', name: 'live', component: () => import('@/pages/LivePage.vue') },
        { path: 'cast', name: 'cast', component: () => import('@/pages/CastPage.vue') },
        { path: 'following', name: 'following', component: () => import('@/pages/FollowingPage.vue') },
        { path: 'settings', name: 'settings', component: () => import('@/pages/SettingsPage.vue') },
        { path: 'about', name: 'about', component: () => import('@/pages/AboutPage.vue') },
        { path: 'profile', name: 'profile', component: () => import('@/pages/ProfilePage.vue') },
        { path: 'page/:id', name: 'userPageView', component: () => import('@/pages/UserPageView.vue') },
        { path: 'shared/:owner/:page', name: 'sharedPageView', component: () => import('@/pages/SharedPageView.vue') }
      ]
    }
  ]
})

export default router
