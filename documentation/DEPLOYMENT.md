# Deployment Guide

This guide covers deployment of the Soroban Cookbook documentation website and compilation service.

## Table of Contents

- [Prerequisites](#prerequisites)
- [Environment Variables](#environment-variables)
- [Compilation Service Setup](#compilation-service-setup)
- [Development Deployment](#development-deployment)
- [Production Deployment](#production-deployment)
- [Troubleshooting](#troubleshooting)

---

## Prerequisites

- Node.js 18+ (for documentation site)
- npm or yarn package manager
- Access to a Soroban compilation API endpoint (see [Compilation Service Setup](#compilation-service-setup))

---

## Environment Variables

All environment configuration uses environment variables. No hardcoded defaults are used.

### Core Configuration

```bash
# REQUIRED: Compilation API endpoint
SOROBAN_COMPILE_API=https://api.sorobancookbook.dev/v1/compile

# OPTIONAL: Request timeout in milliseconds (default: 30000)
SOROBAN_COMPILE_TIMEOUT=30000

# OPTIONAL: Number of retry attempts (default: 3)
SOROBAN_COMPILE_RETRIES=3

# OPTIONAL: Documentation site port (default: 3000)
PORT=3000

# OPTIONAL: Node environment
NODE_ENV=production
```

### Setting Environment Variables

**For local development (.env.local):**

```bash
# Create .env.local file in project root
SOROBAN_COMPILE_API=http://localhost:8000/api/compile
SOROBAN_COMPILE_TIMEOUT=30000
SOROBAN_COMPILE_RETRIES=3
```

**For production deployment:**

Use your hosting platform's secrets/environment management:
- **Vercel**: Project Settings → Environment Variables
- **Netlify**: Site Settings → Build & Deploy → Environment
- **Docker**: `docker run -e SOROBAN_COMPILE_API=...`
- **Kubernetes**: ConfigMap or Secret

---

## Compilation Service Setup

### Option 1: Using Existing Service

If your organization already has a Soroban compilation service running:

```bash
export SOROBAN_COMPILE_API=https://your-api.example.com/v1/compile
```

### Option 2: Self-Hosted Compilation Service

#### Docker Setup

**Dockerfile:**

```dockerfile
FROM node:18-alpine

WORKDIR /app

COPY package*.json ./
RUN npm ci --only=production

COPY . .

EXPOSE 8000

ENV PORT=8000
ENV SOROBAN_COMPILE_RETRIES=3

CMD ["node", "dist/server.js"]
```

**Run the service:**

```bash
# Build image
docker build -t soroban-compile-api:latest .

# Run container
docker run \
  -p 8000:8000 \
  -e PORT=8000 \
  --name soroban-compile \
  soroban-compile-api:latest
```

#### Local Development

```bash
# Install dependencies
npm install

# Start the service
npm run dev:compile-service

# Service will listen on http://localhost:8000
```

### Validating Your Endpoint

Before deploying the documentation site, verify your compilation endpoint:

```bash
# Test health check
curl https://your-api.example.com/v1/compile/health

# Expected response:
# { "status": "ok", "version": "1.0.0" }
```

---

## Development Deployment

### Local Setup

1. **Install dependencies:**
   ```bash
   npm install
   ```

2. **Configure environment:**
   ```bash
   # Create .env.local
   cat > .env.local << EOF
   SOROBAN_COMPILE_API=http://localhost:8000/api/compile
   PORT=3000
   NODE_ENV=development
   EOF
   ```

3. **Start the documentation site:**
   ```bash
   npm run dev
   ```

4. **In another terminal, start the compilation service:**
   ```bash
   npm run dev:compile-service
   ```

5. **Access the site:**
   Open http://localhost:3000

### Testing

```bash
# Run all tests
npm test

# Run compilation service tests specifically
npm test -- compilation-service

# Run with coverage
npm test -- --coverage
```

---

## Production Deployment

### Vercel Deployment

1. **Configure environment variables in Vercel:**
   - Go to Project Settings → Environment Variables
   - Add: `SOROBAN_COMPILE_API` = `https://your-production-api.com/v1/compile`
   - Add: `SOROBAN_COMPILE_TIMEOUT` = `30000`
   - Add: `SOROBAN_COMPILE_RETRIES` = `3`

2. **Deploy:**
   ```bash
   npm run build
   npm run deploy
   ```

### Docker Deployment

1. **Build the production image:**
   ```bash
   docker build -t soroban-cookbook:latest .
   ```

2. **Run with environment variables:**
   ```bash
   docker run \
     -p 3000:3000 \
     -e SOROBAN_COMPILE_API=https://your-api.com/v1/compile \
     -e SOROBAN_COMPILE_TIMEOUT=30000 \
     -e NODE_ENV=production \
     --name soroban-cookbook \
     soroban-cookbook:latest
   ```

### Kubernetes Deployment

**ConfigMap (kube/config.yaml):**

```yaml
apiVersion: v1
kind: ConfigMap
metadata:
  name: soroban-cookbook-config
data:
  SOROBAN_COMPILE_API: https://api.sorobancookbook.dev/v1/compile
  SOROBAN_COMPILE_TIMEOUT: '30000'
  SOROBAN_COMPILE_RETRIES: '3'
```

**Secret (kube/secret.yaml):**

```yaml
apiVersion: v1
kind: Secret
metadata:
  name: soroban-cookbook-secrets
type: Opaque
data:
  API_KEY: <base64-encoded-api-key>
```

**Deployment (kube/deployment.yaml):**

```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: soroban-cookbook
spec:
  replicas: 3
  selector:
    matchLabels:
      app: soroban-cookbook
  template:
    metadata:
      labels:
        app: soroban-cookbook
    spec:
      containers:
      - name: soroban-cookbook
        image: soroban-cookbook:latest
        ports:
        - containerPort: 3000
        envFrom:
        - configMapRef:
            name: soroban-cookbook-config
        - secretRef:
            name: soroban-cookbook-secrets
        livenessProbe:
          httpGet:
            path: /health
            port: 3000
          initialDelaySeconds: 30
          periodSeconds: 10
        readinessProbe:
          httpGet:
            path: /health
            port: 3000
          initialDelaySeconds: 5
          periodSeconds: 5
        resources:
          requests:
            memory: "256Mi"
            cpu: "250m"
          limits:
            memory: "512Mi"
            cpu: "500m"
```

Deploy:

```bash
kubectl apply -f kube/config.yaml
kubectl apply -f kube/secret.yaml
kubectl apply -f kube/deployment.yaml
```

---

## Compilation Service Integration

### Using the Service in Your Application

```typescript
import { CompilationService, createCompilationServiceFromEnv } from './services/compilation-service';

// Option 1: Create from environment variable (recommended)
const service = createCompilationServiceFromEnv();

// Option 2: Explicit configuration
const service = new CompilationService({
  apiEndpoint: process.env.SOROBAN_COMPILE_API || 'http://localhost:8000/api/compile',
  timeout: 30000,
  retries: 3,
});

// Check if service is available
const isHealthy = await service.healthCheck();
if (!isHealthy) {
  console.error('Compilation service is not reachable');
}

// Compile a contract
const result = await service.compile({
  source: contractCode,
  optimizationLevel: 'release',
});

if (result.success) {
  console.log('Compiled successfully:', result.wasm);
} else {
  console.error('Compilation failed:', result.error);
}
```

### Error Handling

The compilation service provides typed error responses:

```typescript
// All compilation responses have this structure:
interface CompileResponse {
  success: boolean;
  wasm?: string;        // If success
  error?: string;       // If failed
  timestamp?: string;
  warnings?: string[];
}

// Handle errors gracefully
const result = await service.compile({ source });
if (!result.success) {
  // Handle specific error cases
  if (result.error.includes('Cannot reach')) {
    // Network/connectivity issue
  } else if (result.error.includes('timed out')) {
    // Request timeout
  } else {
    // Compilation error
  }
}
```

---

## Troubleshooting

### "SOROBAN_COMPILE_API is required"

**Problem:** Service initialization fails with missing environment variable.

**Solution:**
```bash
# Check if the variable is set
echo $SOROBAN_COMPILE_API

# If empty, set it
export SOROBAN_COMPILE_API=https://your-api.com/v1/compile

# For Node.js, use .env file or hosting platform's configuration
```

### "Cannot reach compilation API"

**Problem:** Network error when trying to compile.

**Solution:**
1. Verify the endpoint URL is correct:
   ```bash
   curl https://your-api.com/v1/compile/health
   ```

2. Check network connectivity:
   ```bash
   ping your-api.com
   ```

3. Verify firewall/security rules allow outbound HTTPS

4. Increase timeout if the service is slow:
   ```bash
   export SOROBAN_COMPILE_TIMEOUT=60000  # 60 seconds
   ```

### "Compilation request timed out"

**Problem:** Requests to the compilation API timeout.

**Solution:**
1. Increase the timeout:
   ```bash
   export SOROBAN_COMPILE_TIMEOUT=60000
   ```

2. Check if the compilation service is overloaded

3. Verify network latency:
   ```bash
   ping -c 3 your-api.com
   ```

### "Invalid apiEndpoint URL"

**Problem:** Endpoint URL is not valid HTTP(S).

**Solution:**
- Verify the URL starts with `http://` or `https://`
- Check for typos in the URL
- Ensure no spaces or special characters

Example valid URLs:
- `https://api.sorobancookbook.dev/v1/compile`
- `http://localhost:3000/compile`
- `https://compilation-service.example.com/api/v1/compile`

### Tests Failing

**Run tests with verbose output:**
```bash
npm test -- --reporter=verbose compilation-service.test.ts
```

**Common issues:**
- Mock axios not properly set up
- Environment variables not stubbed in tests
- Timing issues with async operations

---

## Security Considerations

1. **Never commit credentials:**
   - Add `.env.local` to `.gitignore`
   - Use hosting platform's secret management

2. **Validate all inputs:**
   - The compilation service validates URLs
   - Compilation endpoints should validate source code size

3. **Use HTTPS in production:**
   - Always use `https://` for production endpoints
   - Never use `http://` for sensitive operations

4. **Rate limiting:**
   - Implement rate limiting on the compilation API
   - Set reasonable timeout/retry values

---

## Support

For issues related to the compilation service or deployment:

1. Check the [troubleshooting section](#troubleshooting)
2. Review environment variable configuration
3. Verify the compilation endpoint is running and accessible
4. Check application logs for detailed error messages

For Soroban-specific issues, see [Soroban Documentation](https://developers.stellar.org/docs/learn/stellar-smart-contracts).

