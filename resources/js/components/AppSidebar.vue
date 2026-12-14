<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { Bot, FileText, ListChecks, Users } from '@lucide/vue';
import { computed } from 'vue';
import AppLogo from '@/components/AppLogo.vue';
import NavMain from '@/components/NavMain.vue';
import NavUser from '@/components/NavUser.vue';
import {
    Sidebar,
    SidebarContent,
    SidebarFooter,
    SidebarHeader,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
} from '@/components/ui/sidebar';
import { index as textsIndex } from '@/routes/texts';
import { edit as aiSettingsEdit } from '@/routes/ai-settings';
import { index as commonMistakesIndex } from '@/routes/common-mistakes';
import { index as usersIndex } from '@/routes/users';
import type { NavItem } from '@/types';

const page = usePage();
const isAdmin = computed(() => page.props.auth.user.is_admin);

const mainNavItems: NavItem[] = [
    {
        title: 'Texts',
        href: textsIndex(),
        icon: FileText,
    },
    {
        title: 'Common mistakes',
        href: commonMistakesIndex(),
        icon: ListChecks,
    },
];

const adminNavItems: NavItem[] = [
    {
        title: 'Users',
        href: usersIndex(),
        icon: Users,
    },
    {
        title: 'AI settings',
        href: aiSettingsEdit(),
        icon: Bot,
    },
];
</script>

<template>
    <Sidebar collapsible="icon" variant="inset">
        <SidebarHeader>
            <SidebarMenu>
                <SidebarMenuItem>
                    <SidebarMenuButton size="lg" as-child>
                        <Link :href="textsIndex()">
                            <AppLogo />
                        </Link>
                    </SidebarMenuButton>
                </SidebarMenuItem>
            </SidebarMenu>
        </SidebarHeader>

        <SidebarContent>
            <NavMain label="Learn" :items="mainNavItems" />
            <NavMain v-if="isAdmin" label="Admin" :items="adminNavItems" />
        </SidebarContent>

        <SidebarFooter>
            <NavUser />
        </SidebarFooter>
    </Sidebar>
    <slot />
</template>
