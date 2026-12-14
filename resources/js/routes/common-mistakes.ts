import { modelRoute, route } from './route';

export const index = route('get', '/common-mistakes');
export const destroy = modelRoute('delete', (id) => `/common-mistakes/${id}`);
