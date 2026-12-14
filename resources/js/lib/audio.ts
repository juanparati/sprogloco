import { postJson } from '@/lib/request';

/**
 * Request an MP3 from one of the speech endpoints.
 */
export async function fetchAudio(
    url: string,
    body: Record<string, unknown> = {},
): Promise<Blob> {
    const response = await postJson(
        url,
        body,
        "Couldn't create the audio, try again.",
    );

    return response.blob();
}

// An empty WAV, used to unlock playback.
const silence =
    'data:audio/wav;base64,UklGRiQAAABXQVZFZm10IBAAAAABAAEARKwAAIhYAQACABAAZGF0YQAAAAA=';

/**
 * Start playback straight from a click, so Safari lets the same element play the real
 * audio once a request finishes instead of blocking it as autoplay.
 */
export function unlockPlayback(audio: HTMLAudioElement): void {
    audio.src = silence;
    audio.play().catch(() => {
        // Only unlocks playback; the real audio follows.
    });
}
