# syntax=docker/dockerfile:1

# Build for the Docker host's architecture (amd64 or arm64).
FROM rust:1.100-bookworm AS builder
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations
RUN cargo build --release --locked --bin AI-automation

# Claude Code is installed inside the container, not mounted from the host.
FROM node:22-bookworm-slim AS runtime
ARG CLAUDE_CODE_VERSION=latest
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates git ripgrep libssl3 \
    && rm -rf /var/lib/apt/lists/* \
    && npm install --global "@anthropic-ai/claude-code@${CLAUDE_CODE_VERSION}" \
    && npm cache clean --force

ENV NODE_ENV=production \
    HOME=/home/node \
    CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1
WORKDIR /app
COPY --from=builder /build/target/release/AI-automation /usr/local/bin/ai-automation
COPY promt_for_questions.txt ./promt_for_questions.txt
RUN chown node:node /app
USER node
# Verify that the same unprivileged user as the app can launch Claude CLI.
RUN claude --version

ENTRYPOINT ["/usr/local/bin/ai-automation"]
