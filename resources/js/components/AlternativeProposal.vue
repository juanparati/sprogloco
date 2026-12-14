<script setup lang="ts">
import { Sparkles } from '@lucide/vue';
import { ref } from 'vue';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import type { Alternative } from '@/types';

const props = defineProps<{
    request: () => Promise<Alternative>;
}>();

const isLoading = ref(false);
const alternative = ref<Alternative | null>(null);
const error = ref<string | null>(null);

async function propose() {
    isLoading.value = true;
    error.value = null;

    try {
        alternative.value = await props.request();
    } catch (failure) {
        alternative.value = null;
        error.value =
            failure instanceof Error
                ? failure.message
                : "Couldn't propose an alternative, try again.";
    } finally {
        isLoading.value = false;
    }
}
</script>

<template>
    <div class="flex flex-col gap-2">
        <div>
            <Button
                variant="outline"
                size="sm"
                :disabled="isLoading"
                title="Ask for another way to say the same thing"
                @click="propose"
            >
                <Spinner v-if="isLoading" />
                <Sparkles v-else />
                {{ alternative ? 'Propose another' : 'Propose alternative' }}
            </Button>
        </div>

        <div v-if="alternative" class="rounded-lg bg-muted/50 p-3 text-sm">
            <p class="leading-relaxed whitespace-pre-line">
                {{ alternative.alternative }}
            </p>
            <p class="mt-2 text-muted-foreground">{{ alternative.note }}</p>
        </div>

        <p v-else-if="error" class="text-sm text-destructive">{{ error }}</p>
    </div>
</template>
