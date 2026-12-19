FROM node:22.13.1-bookworm-slim
ENV NODE_ENV=production
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci --omit=dev --ignore-scripts=false
COPY src ./src
RUN mkdir -p /var/lib/mataemna-whatsapp && chown -R node:node /var/lib/mataemna-whatsapp /app
USER node
EXPOSE 8787
CMD ["node", "src/server.mjs"]
