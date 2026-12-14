<script setup lang="ts">
import { router, useForm } from '@inertiajs/vue3';
import { KeyRound } from '@lucide/vue';
import { computed, ref } from 'vue';
import ConfirmDialog from '@/components/ConfirmDialog.vue';
import InputError from '@/components/InputError.vue';
import PasswordInput from '@/components/PasswordInput.vue';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Label } from '@/components/ui/label';
import { Spinner } from '@/components/ui/spinner';
import { destroy, update } from '@/routes/provider-keys';

type ProviderKey = {
    value: string;
    label: string;
    source: 'page' | 'env' | null;
    masked: string | null;
};

const props = defineProps<{
    providerKeys: ProviderKey[];
}>();

const form = useForm({
    keys: Object.fromEntries(
        props.providerKeys.map((provider) => [provider.value, '']),
    ) as Record<string, string>,
});

const replacing = ref<string[]>([]);
const hasNewKeys = computed(() =>
    Object.values(form.keys).some((key) => key.trim() !== ''),
);

const keyToRemove = ref<ProviderKey | null>(null);
const isRemoveOpen = ref(false);
const isRemoving = ref(false);

function showsInput(provider: ProviderKey): boolean {
    return (
        provider.source !== 'page' || replacing.value.includes(provider.value)
    );
}

function submit() {
    form.submit(update(), {
        preserveScroll: true,
        onSuccess: () => {
            form.reset();
            replacing.value = [];
        },
    });
}

function confirmRemove(provider: ProviderKey) {
    keyToRemove.value = provider;
    isRemoveOpen.value = true;
}

function removeKey() {
    if (!keyToRemove.value) {
        return;
    }

    router.visit(destroy(keyToRemove.value.value), {
        preserveScroll: true,
        preserveState: true,
        onStart: () => (isRemoving.value = true),
        onFinish: () => (isRemoving.value = false),
        onSuccess: () => (isRemoveOpen.value = false),
    });
}
</script>

<template>
    <section class="flex flex-col gap-6">
        <p class="text-sm text-muted-foreground">
            Keys are stored encrypted and never shown again in full. A key saved
            here takes priority over the one in the .env file.
        </p>

        <form class="space-y-6" @submit.prevent="submit">
            <div
                v-for="provider in providerKeys"
                :key="provider.value"
                class="grid gap-2"
            >
                <div class="flex flex-wrap items-center justify-between gap-2">
                    <Label :for="`key-${provider.value}`">
                        {{ provider.label }}
                    </Label>
                    <Badge v-if="provider.source === 'env'" variant="outline">
                        Set in .env
                    </Badge>
                </div>

                <div
                    v-if="provider.source === 'page'"
                    class="flex flex-wrap items-center gap-2"
                >
                    <span
                        class="flex items-center gap-2 font-mono text-sm text-muted-foreground"
                    >
                        <KeyRound class="size-4" />
                        {{ provider.masked }}
                    </span>
                    <Button
                        v-if="!replacing.includes(provider.value)"
                        type="button"
                        variant="outline"
                        size="sm"
                        @click="replacing.push(provider.value)"
                    >
                        Replace
                    </Button>
                    <Button
                        type="button"
                        variant="ghost"
                        size="sm"
                        @click="confirmRemove(provider)"
                    >
                        Remove
                    </Button>
                </div>

                <PasswordInput
                    v-if="showsInput(provider)"
                    :id="`key-${provider.value}`"
                    v-model="form.keys[provider.value]"
                    autocomplete="off"
                    spellcheck="false"
                    :placeholder="
                        provider.source === 'env'
                            ? 'Override the .env key'
                            : 'Paste the API key'
                    "
                />
                <InputError
                    :message="
                        (form.errors as Record<string, string>)[
                            `keys.${provider.value}`
                        ]
                    "
                />
            </div>

            <InputError :message="form.errors.keys" />

            <Button type="submit" :disabled="!hasNewKeys || form.processing">
                <Spinner v-if="form.processing" />
                Save keys
            </Button>
        </form>

        <ConfirmDialog
            v-model:open="isRemoveOpen"
            :title="`Remove the ${keyToRemove?.label ?? ''} key?`"
            description="The provider falls back to the key in the .env file, if there is one. Otherwise it can't be used until you add a key again."
            confirm-label="Remove key"
            :processing="isRemoving"
            @confirm="removeKey"
        />
    </section>
</template>
