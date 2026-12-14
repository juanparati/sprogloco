<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';
import { KeyRound } from '@lucide/vue';
import Heading from '@/components/Heading.vue';
import InputError from '@/components/InputError.vue';
import ProviderKeysForm from '@/components/ProviderKeysForm.vue';
import SpeechSettingsForm from '@/components/SpeechSettingsForm.vue';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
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
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { edit, update } from '@/routes/ai-settings';

type Provider = {
    value: string;
    label: string;
    configured: boolean;
    defaultModel: string;
};

defineOptions({
    layout: {
        breadcrumbs: [
            {
                title: 'AI settings',
                href: edit(),
            },
        ],
    },
});

const props = defineProps<{
    providers: Provider[];
    current: { provider: string; model: string; saved: boolean } | null;
    speechProviders: {
        value: string;
        label: string;
        configured: boolean;
        defaultModel: string;
        defaultVoice: string;
    }[];
    speech: { provider: string; model: string; voice: string } | null;
    providerKeys: {
        value: string;
        label: string;
        source: 'page' | 'env' | null;
        masked: string | null;
    }[];
}>();

const form = useForm({
    provider: props.current?.provider ?? '',
    model: props.current?.model ?? '',
});

function selectProvider(value: unknown) {
    const provider = props.providers.find((item) => item.value === value);

    if (!provider) {
        return;
    }

    form.provider = provider.value;
    form.model = provider.defaultModel;
}

function providerLabel(value: string): string {
    return props.providers.find((item) => item.value === value)?.label ?? value;
}

function submit() {
    form.submit(update(), { preserveScroll: true });
}
</script>

<template>
    <Head title="AI settings" />

    <div class="flex max-w-xl flex-col gap-6 p-4">
        <Heading
            title="AI settings"
            description="The AI providers used for translations and text-to-speech"
        />

        <Tabs :default-value="current ? 'translation' : 'keys'">
            <TabsList>
                <TabsTrigger value="translation">Translation</TabsTrigger>
                <TabsTrigger value="speech">Text-to-speech</TabsTrigger>
                <TabsTrigger value="keys">API keys</TabsTrigger>
            </TabsList>

            <TabsContent value="translation" class="mt-4 flex flex-col gap-6">
                <p class="text-sm text-muted-foreground">
                    The provider and model every translation uses.
                </p>

                <Alert v-if="!current">
                    <KeyRound class="size-4" />
                    <AlertTitle>No provider has an API key</AlertTitle>
                    <AlertDescription>
                        Add one in the API keys tab.
                    </AlertDescription>
                </Alert>

                <p
                    v-else-if="!current.saved"
                    class="text-sm text-muted-foreground"
                >
                    Nothing saved yet. Translations use
                    {{ providerLabel(current.provider) }} with its default model
                    until you save.
                </p>

                <form class="space-y-6" @submit.prevent="submit">
                    <div class="grid gap-2">
                        <Label for="provider">Provider</Label>
                        <Select
                            :model-value="form.provider"
                            :disabled="!current"
                            @update:model-value="selectProvider"
                        >
                            <SelectTrigger id="provider" class="w-full">
                                <SelectValue placeholder="Choose a provider" />
                            </SelectTrigger>
                            <SelectContent>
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
                            Only providers with an API key can be selected. Add
                            keys in the API keys tab.
                        </p>
                        <InputError :message="form.errors.provider" />
                    </div>

                    <div class="grid gap-2">
                        <Label for="model">Model</Label>
                        <Input
                            id="model"
                            v-model="form.model"
                            :disabled="!current"
                            required
                            autocomplete="off"
                            spellcheck="false"
                        />
                        <p class="text-sm text-muted-foreground">
                            The model ID exactly as the provider names it.
                            Choosing a provider fills in its default.
                        </p>
                        <InputError :message="form.errors.model" />
                    </div>

                    <Button
                        type="submit"
                        :disabled="!current || form.processing"
                    >
                        <Spinner v-if="form.processing" />
                        Save
                    </Button>
                </form>
            </TabsContent>

            <TabsContent value="speech" class="mt-4">
                <SpeechSettingsForm
                    :providers="speechProviders"
                    :current="speech"
                />
            </TabsContent>

            <TabsContent value="keys" class="mt-4">
                <ProviderKeysForm :provider-keys="providerKeys" />
            </TabsContent>
        </Tabs>
    </div>
</template>
