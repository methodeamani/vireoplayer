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
        { path: 'favorites', name: 'favorites', component: () => import('@/pages/FavoritesPage.vue') },
        { path: 'recent', name: 'recent', component: () => import('@/pages/RecentPage.vue') },
        { path: 'streaming', name: 'streaming', component: () => import('@/pages/StreamingPage.vue') },
        { path: 'live', name: 'live', component: () => import('@/pages/LivePage.vue') },
        { path: 'cast', name: 'cast', component: () => import('@/pages/CastPage.vue') },
        { path: 'following', name: 'following', component: () => import('@/pages/FollowingPage.vue') },
        { path: 'settings', name: 'settings', component: () => import('@/pages/SettingsPage.vue') },
        { path: 'about', name: 'about', component: () => import('@/pages/AboutPage.vue') },
        { path: 'profile', name: 'profile', component: () => import('@/pages/ProfilePage.vue') },
        { path: 'page/:id', name: 'userPageView', component: () => import('@/pages/UserPageView.vue') },
        { path: 'shared/:owner/:page', name: 'sharedPageView', component: () => import('@/pages/SharedPageView.vue') },
        // AI Features
        { path: 'ai/voice', name: 'aiVoice', component: () => import('@/pages/ai/AIVoicePage.vue') },
        { path: 'ai/music', name: 'aiMusic', component: () => import('@/pages/ai/AIMusicPage.vue') },
        { path: 'ai/enhancement', name: 'aiEnhancement', component: () => import('@/pages/ai/AIEnhancementPage.vue') },
        { path: 'ai/recommendations', name: 'aiRecommendations', component: () => import('@/pages/ai/AIRecommendationsPage.vue') },
        { path: 'ai/singing/learn', name: 'aiSingingLearn', component: () => import('@/pages/ai/singing/AISingingLearnPage.vue') },
        { path: 'ai/singing/practice', name: 'aiSingingPractice', component: () => import('@/pages/ai/singing/AISingingPracticePage.vue') },
        { path: 'ai/singing/analyze', name: 'aiSingingAnalyze', component: () => import('@/pages/ai/singing/AISingingAnalyzePage.vue') },
        { path: 'ai/voice-changer', name: 'aiVoiceChanger', component: () => import('@/pages/ai/AIVoiceChangerPage.vue') },
        { path: 'ai/singing-generator', name: 'aiSingingGenerator', component: () => import('@/pages/ai/AISingingGeneratorPage.vue') },
        { path: 'ai/karaoke', name: 'aiKaraoke', component: () => import('@/pages/ai/AIKaraokePage.vue') },
        { path: 'ai/vocal-remover', name: 'aiVocalRemover', component: () => import('@/pages/ai/AIVocalRemoverPage.vue') },
        { path: 'ai/duet', name: 'aiDuet', component: () => import('@/pages/ai/AIDuetPage.vue') }
      ]
    }
  ]
})

export default router
