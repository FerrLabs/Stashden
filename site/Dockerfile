FROM node:26-slim AS build
WORKDIR /build
RUN npm install -g corepack@0.36.0 && corepack enable
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml ./
COPY web/package.json web/
COPY site/package.json site/
RUN pnpm install --frozen-lockfile --filter @stashden/site...
COPY tsconfig.base.json ./
COPY site site
COPY docs docs
RUN pnpm --filter @stashden/site build

FROM docker.io/nginxinc/nginx-unprivileged:alpine
COPY --from=build /build/site/dist /usr/share/nginx/html
COPY site/nginx.conf /etc/nginx/conf.d/default.conf
USER 101
EXPOSE 8080
