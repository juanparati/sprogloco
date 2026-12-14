<script setup lang="ts">
import { Download, Pause, Play } from '@lucide/vue';
import { onBeforeUnmount, ref } from 'vue';
import { Button } from '@/components/ui/button';
import {
    Select,
    SelectContent,
    SelectItem,
    SelectTrigger,
    SelectValue,
} from '@/components/ui/select';
import { Spinner } from '@/components/ui/spinner';
import { unlockPlayback } from '@/lib/audio';

const props = defineProps<{
    request: () => Promise<Blob>;
    fileName: string;
}>();

const speeds = ['0.5', '0.75', '1', '1.25'];
const speedStorageKey = 'sprogloco.speech-speed';

const speed = ref(storedSpeed());
const isLoading = ref(false);
const isPlaying = ref(false);
const error = ref<string | null>(null);

let player: HTMLAudioElement | null = null;
let audioUrl: string | null = null;

function storedSpeed(): string {
    try {
        const value = localStorage.getItem(speedStorageKey);

        return value && speeds.includes(value) ? value : '1';
    } catch {
        return '1';
    }
}

function getPlayer(): HTMLAudioElement {
    if (player) {
        return player;
    }

    const audio = new Audio();
    audio.preservesPitch = true;
    audio.addEventListener('playing', () => {
        isPlaying.value = audio.src === audioUrl;
    });
    audio.addEventListener('pause', () => (isPlaying.value = false));
    audio.addEventListener('ended', () => (isPlaying.value = false));
    player = audio;

    return audio;
}

async function loadAudio(): Promise<string | null> {
    if (audioUrl) {
        return audioUrl;
    }

    isLoading.value = true;
    error.value = null;

    try {
        audioUrl = URL.createObjectURL(await props.request());

        return audioUrl;
    } catch (exception) {
        error.value =
            exception instanceof Error
                ? exception.message
                : "Couldn't create the audio, try again.";

        return null;
    } finally {
        isLoading.value = false;
    }
}

async function togglePlay() {
    const audio = getPlayer();

    if (isPlaying.value) {
        audio.pause();

        return;
    }

    if (!audioUrl) {
        unlockPlayback(audio);
    }

    const url = await loadAudio();

    if (!url) {
        return;
    }

    if (audio.src !== url) {
        audio.src = url;
    }

    audio.defaultPlaybackRate = Number(speed.value);
    audio.playbackRate = Number(speed.value);

    try {
        await audio.play();
    } catch {
        error.value = "Couldn't play the audio.";
    }
}

function changeSpeed(value: unknown) {
    speed.value = String(value);

    if (player) {
        player.defaultPlaybackRate = Number(speed.value);
        player.playbackRate = Number(speed.value);
    }

    try {
        localStorage.setItem(speedStorageKey, speed.value);
    } catch {
        // The speed just isn't remembered.
    }
}

async function download() {
    const url = await loadAudio();

    if (!url) {
        return;
    }

    const link = document.createElement('a');
    link.href = url;
    link.download = props.fileName;
    link.click();
}

onBeforeUnmount(() => {
    player?.pause();

    if (audioUrl) {
        URL.revokeObjectURL(audioUrl);
    }
});
</script>

<template>
    <div class="flex flex-wrap items-center gap-2">
        <Button
            variant="outline"
            size="sm"
            :disabled="isLoading"
            @click="togglePlay"
        >
            <Spinner v-if="isLoading" />
            <Pause v-else-if="isPlaying" />
            <Play v-else />
            {{ isPlaying ? 'Pause' : 'Play' }}
        </Button>
        <Select :model-value="speed" @update:model-value="changeSpeed">
            <SelectTrigger size="sm" class="w-24" aria-label="Playback speed">
                <SelectValue />
            </SelectTrigger>
            <SelectContent>
                <SelectItem
                    v-for="option in speeds"
                    :key="option"
                    :value="option"
                >
                    {{ option }}×
                </SelectItem>
            </SelectContent>
        </Select>
        <Button
            variant="ghost"
            size="icon"
            :disabled="isLoading"
            title="Download MP3"
            @click="download"
        >
            <Download />
            <span class="sr-only">Download MP3</span>
        </Button>
        <p v-if="error" class="text-sm text-red-600 dark:text-red-500">
            {{ error }}
        </p>
    </div>
</template>
