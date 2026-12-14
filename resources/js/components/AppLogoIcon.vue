<script setup lang="ts">
import { useId } from 'vue';
import type { HTMLAttributes } from 'vue';

defineOptions({
    inheritAttrs: false,
});

type Props = {
    className?: HTMLAttributes['class'];
};

defineProps<Props>();

// Each logo on the page needs its own mask id.
const maskId = useId();
</script>

<template>
    <svg
        xmlns="http://www.w3.org/2000/svg"
        viewBox="0 0 40 40"
        :class="className"
        v-bind="$attrs"
    >
        <mask :id="maskId">
            <rect width="40" height="40" fill="white" />
            <!-- A curly brace lying down with its point at the bottom, cut out as a smile. -->
            <path
                d="M10 14.5C12 18.5 15.5 19.5 18 19.5Q20 19.5 20 21.5Q20 19.5 22 19.5C24.5 19.5 28 18.5 30 14.5"
                fill="none"
                stroke="black"
                stroke-width="3.5"
                stroke-linecap="round"
                stroke-linejoin="round"
            />
        </mask>
        <path
            fill="currentColor"
            :mask="`url(#${maskId})`"
            d="M10 4h20a7 7 0 0 1 7 7v12a7 7 0 0 1-7 7H18l-8 7v-7a7 7 0 0 1-7-7V11a7 7 0 0 1 7-7Z"
        />
    </svg>
</template>
