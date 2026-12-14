import { modelRoute, route } from './route';

export const index = route('get', '/texts');
export const create = route('get', '/texts/create');
export const show = modelRoute('get', (id) => `/texts/${id}`);
export const store = route('post', '/texts');
export const update = modelRoute('put', (id) => `/texts/${id}`);
export const destroy = modelRoute('delete', (id) => `/texts/${id}`);
