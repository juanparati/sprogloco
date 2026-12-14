<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { Volume2 } from '@lucide/vue';
import { computed, onBeforeUnmount, ref } from 'vue';
import InputError from '@/components/InputError.vue';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import {
    Select,
    SelectContent,
    SelectItem,
    SelectTrigger,
    SelectValue,
} from '@/components/ui/select';
import { Spinner } from '@/components/ui/spinner';
import { fetchAudio, unlockPlayback } from '@/lib/audio';
import { sample, update } from '@/routes/speech-settings';

type SpeechProvider = {
    value: string;
    label: string;
    configured: boolean;
    defaultModel: string;
    defaultVoice: string;
};

const props = defineProps<{
    providers: SpeechProvider[];
    current: { provider: string; model: string; voice: string } | null;
}>();

// Select items can't use an empty value, so "off" stands in for no provider.
const off = 'off';

const elevenLabsVoices =
    'george, sarah, adam, alice, bella, bill, brian, callum, charlie, chris, daniel, eric, harry, jessica, laura, liam, lily, matilda, river, roger, will';

const form = useForm({
    provider: props.current?.provider ?? off,
    model: props.current?.model ?? '',
    voice: props.current?.voice ?? '',
}).transform((data) => ({
    ...data,
    provider: data.provider === off ? null : data.provider,
}));

const isOff = computed(() => form.provider === off);
const tryError = ref<string | null>(null);
const isTrying = ref(false);
let sampleUrl: string | null = null;

function selectProvider(value: unknown) {
    form.provider = String(value);
    const provider = props.providers.find((item) => item.value === value);

    if (provider) {
        form.model = provider.defaultModel;
        form.voice = provider.defaultVoice;
    }
}

function submit() {
    form.submit(update(), { preserveScroll: true });
}

async function tryVoice() {
    tryError.value = null;
    isTrying.value = true;

    const audio = new Audio();
    unlockPlayback(audio);

    try {
        const blob = await fetchAudio(sample().url, {
            provider: form.provider,
            model: form.model,
            voice: form.voice,
        });

        if (sampleUrl) {
            URL.revokeObjectURL(sampleUrl);
        }

        sampleUrl = URL.createObjectURL(blob);
        audio.src = sampleUrl;
        await audio.play();
    } catch (exception) {
        tryError.value =
            exception instanceof Error
                ? exception.message
                : "Couldn't create the audio, try again.";
    } finally {
        isTrying.value = false;
    }
}

onBeforeUnmount(() => {
    if (sampleUrl) {
        URL.revokeObjectURL(sampleUrl);
    }
});
</script>

<template>
    <section class="flex flex-col gap-6">
        <p class="text-sm text-muted-foreground">
            Lets users listen to their corrected texts. Off until you choose a
            provider.
        </p>

        <form class="space-y-6" @submit.prevent="submit">
            <div class="grid gap-2">
                <Label for="speech-provider">Provider</Label>
                <Select
                    :model-value="form.provider"
                    @update:model-value="selectProvider"
                >
                    <SelectTrigger id="speech-provider" class="w-full">
                        <SelectValue />
                    </SelectTrigger>
                    <SelectContent>
                        <SelectItem :value="off">Off</SelectItem>
                        <SelectItem
                            v-for="provider in providers"
                            :key="provider.value"
                            :value="provider.value"
                            :disabled="!provider.configured"
                        >
                            {{ provider.label }}
                            <span
                                v-if="!provider.configured"
                                class="text-muted-foreground"
                            >
                                (no API key)
                            </span>
                        </SelectItem>
                    </SelectContent>
                </Select>
                <p class="text-sm text-muted-foreground">
                    Add the OpenRouter or ElevenLabs key in the API keys tab.
                </p>
                <InputError :message="form.errors.provider" />
            </div>

            <template v-if="!isOff">
                <div class="grid gap-2">
                    <Label for="speech-model">Model</Label>
                    <Input
                        id="speech-model"
                        v-model="form.model"
                        required
                        autocomplete="off"
                        spellcheck="false"
                    />
                    <InputError :message="form.errors.model" />
                </div>

                <div class="grid gap-2">
                    <Label for="speech-voice">Voice</Label>
                    <Input
                        id="speech-voice"
                        v-model="form.voice"
                        required
                        autocomplete="off"
                        spellcheck="false"
                    />
                    <p class="text-sm text-muted-foreground">
                        <template v-if="form.provider === 'eleven'">
                            Any voice ID from your ElevenLabs account.
                        </template>
                        <template
                            v-else-if="form.model.startsWith('mistralai/')"
                        >
                            A Mistral preset voice, such as gb_jane_neutral or
                            en_paul_neutral, or the ID of a voice you cloned.
                        </template>
                        <template
                            v-else-if="form.model.startsWith('elevenlabs/')"
                        >
                            Voices for the ElevenLabs models:
                            {{ elevenLabsVoices }}.
                        </template>
                        <template v-else>
                            The voice name the model expects.
                        </template>
                    </p>
                    <InputError :message="form.errors.voice" />
                </div>
            </template>

            <div class="flex flex-wrap items-center gap-3">
                <Button type="submit" :disabled="form.processing">
                    <Spinner v-if="form.processing" />
                    Save
                </Button>
                <Button
                    v-if="!isOff"
                    type="button"
                    variant="outline"
                    :disabled="isTrying || !form.model || !form.voice"
                    @click="tryVoice"
                >
                    <Spinner v-if="isTrying" />
                    <Volume2 v-else />
                    Try it
                </Button>
                <p
                    v-if="tryError"
                    class="text-sm text-red-600 dark:text-red-500"
                >
                    {{ tryError }}
                </p>
            </div>
        </form>
    </section>
</template>
