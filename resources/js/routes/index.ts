import { route } from './route';

export const home = route('get', '/');
export const logout = route('post', '/logout');
