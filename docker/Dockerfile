# Packs the Linux binaries built by .github/workflows/release.yml (docker-bin/<arch>/ownshot).
# Ubuntu 24.04 matches the glibc of the GitHub runners that build them; ffmpeg makes previews.
FROM ubuntu:24.04

ARG TARGETARCH
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates ffmpeg \
    && rm -rf /var/lib/apt/lists/*
COPY docker-bin/${TARGETARCH}/ownshot /usr/local/bin/ownshot

LABEL io.modelcontextprotocol.server.name="io.github.hexadecimil/ownshot"
LABEL org.opencontainers.image.source="https://github.com/hexadecimil/ownshot"
LABEL org.opencontainers.image.description="MCP server + REST API for AI image and video generation across 40+ providers"
LABEL org.opencontainers.image.licenses="MIT"

ENV OWNSHOT_HOME=/data
VOLUME /data
ENTRYPOINT ["ownshot"]
CMD ["mcp"]
