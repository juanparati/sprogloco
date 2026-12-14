/**
 * Post JSON to one of the endpoints that answer with something Inertia's HTTP helpers
 * can't carry, such as audio. Errors answer with JSON, whose `message` is thrown.
 */
export async function postJson(
    url: string,
    body: Record<string, unknown>,
    fallbackMessage: string,
): Promise<Response> {
    let response: Response;

    try {
        response = await fetch(url, {
            method: 'POST',
            credentials: 'same-origin',
            headers: {
                Accept: 'application/json',
                'Content-Type': 'application/json',
                'X-Requested-With': 'XMLHttpRequest',
                'X-XSRF-TOKEN': xsrfToken(),
            },
            body: JSON.stringify(body),
        });
    } catch {
        throw new Error(
            "Couldn't reach SprogLoco. Check your connection and try again.",
        );
    }

    if (!response.ok) {
        throw new Error(await errorMessage(response, fallbackMessage));
    }

    return response;
}

async function errorMessage(
    response: Response,
    fallbackMessage: string,
): Promise<string> {
    try {
        const data = (await response.json()) as { message?: string };

        return data.message ?? fallbackMessage;
    } catch {
        return fallbackMessage;
    }
}

function xsrfToken(): string {
    const match = document.cookie.match(/(?:^|; )XSRF-TOKEN=([^;]*)/);

    return match ? decodeURIComponent(match[1]) : '';
}
