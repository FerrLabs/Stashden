FROM node:26-slim AS build
WORKDIR /build
RUN npm install -g corepack@0.36.0 && corepack enable
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml ./
COPY web/package.json web/
COPY site/package.json site/
RUN pnpm install --frozen-lockfile --filter @stashden/site...
COPY tsconfig.base.json ./
COPY site site
RUN pnpm --filter @stashden/site build

FROM docker.io/nginxinc/nginx-unprivileged:alpine@sha256:b5047b9b76845eac124358373c6852377c52e4b05834a47647e955dd91cb8f1e
COPY --from=build /build/site/dist /usr/share/nginx/html
COPY site/nginx.conf /etc/nginx/conf.d/default.conf
EXPOSE 8080
