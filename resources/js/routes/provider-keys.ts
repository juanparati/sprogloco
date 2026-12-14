import { modelRoute, route } from './route';

export const update = route('put', '/ai-settings/keys');
export const destroy = modelRoute<'delete', string>(
    'delete',
    (provider) => `/ai-settings/keys/${provider}`,
);
