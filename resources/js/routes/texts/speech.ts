import { modelRoute } from '../route';

export const store = modelRoute('post', (id) => `/texts/${id}/speech`);
