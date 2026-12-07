import { Api } from './pages/api/api';
import { Home } from './pages/home/home';
import { Install } from './pages/install/install';
import { NotFound } from './pages/not-found/not-found';
import { siteRoutes } from './route-table';

export const routes = siteRoutes({ home: Home, install: Install, api: Api, notFound: NotFound });
