# Showreel Docker Image

Terminal-to-cinema demo recorder with AI editing.

## Quick Start

```bash
docker run -p 8080:8080 ghcr.io/vikasbudde/showreel:latest
```

## With PostgreSQL

```bash
docker-compose up -d
```

## Environment Variables

| Variable | Description |
|----------|-------------|
| `DATABASE_URL` | PostgreSQL connection string |
| `SHOWREEL_S3_BUCKET` | S3 bucket for cloud storage |
| `OPENAI_API_KEY` | API key for AI features |
| `GOOGLE_CLIENT_ID` | OAuth client ID |
| `GOOGLE_CLIENT_SECRET` | OAuth client secret |

## Tags

- `latest` — Latest stable release
- `v0.1.0` — Specific version
- `main` — Latest development build
- `sha-abc1234` — Specific commit

## Supported Platforms

- `linux/amd64`
- `linux/arm64`
