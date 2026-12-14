export type Method = 'get' | 'post' | 'put' | 'patch' | 'delete';

export type QueryParams = Record<
    string,
    string | number | boolean | null | undefined
>;

export interface RouteOptions {
    query?: QueryParams;
}

export interface RouteDefinition<M extends Method = Method> {
    url: string;
    method: M;
}

export interface RouteFormDefinition<M extends Method = Method> {
    action: string;
    method: M;
}

export interface Route<M extends Method> {
    (options?: RouteOptions): RouteDefinition<M>;
    url(options?: RouteOptions): string;
    form(options?: RouteOptions): RouteFormDefinition<M>;
}

export interface ModelRoute<M extends Method, P = number> {
    (param: P, options?: RouteOptions): RouteDefinition<M>;
    url(param: P, options?: RouteOptions): string;
    form(param: P, options?: RouteOptions): RouteFormDefinition<M>;
}

function queryString(options?: RouteOptions): string {
    const params = new URLSearchParams();

    for (const [key, value] of Object.entries(options?.query ?? {})) {
        if (value !== null && value !== undefined) {
            params.set(key, String(value));
        }
    }

    const query = params.toString();

    return query === '' ? '' : `?${query}`;
}

export function route<M extends Method>(method: M, path: string): Route<M> {
    const url = (options?: RouteOptions) => path + queryString(options);
    const definition = (options?: RouteOptions) => ({
        url: url(options),
        method,
    });

    definition.url = url;
    definition.form = (options?: RouteOptions) => ({
        action: url(options),
        method,
    });

    return definition;
}

export function modelRoute<M extends Method, P = number>(
    method: M,
    path: (param: P) => string,
): ModelRoute<M, P> {
    const url = (param: P, options?: RouteOptions) =>
        path(param) + queryString(options);
    const definition = (param: P, options?: RouteOptions) => ({
        url: url(param, options),
        method,
    });

    definition.url = url;
    definition.form = (param: P, options?: RouteOptions) => ({
        action: url(param, options),
        method,
    });

    return definition;
}
