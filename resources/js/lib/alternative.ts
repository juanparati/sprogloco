import { postJson } from '@/lib/request';
import type { Alternative } from '@/types';

/**
 * Ask for another way to say a corrected text.
 */
export async function fetchAlternative(
    url: string,
    text: string,
): Promise<Alternative> {
    const response = await postJson(
        url,
        { text },
        "Couldn't propose an alternative, try again.",
    );

    return (await response.json()) as Alternative;
}
