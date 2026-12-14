import { modelRoute, route } from './route';

export const index = route('get', '/users');
export const store = route('post', '/users');
export const update = modelRoute('put', (id) => `/users/${id}`);
export const destroy = modelRoute('delete', (id) => `/users/${id}`);
