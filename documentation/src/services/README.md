# Compilation Service

The compilation service provides a typed TypeScript client for interacting with the Soroban contract compilation API. It handles network errors, retries, and validation gracefully.

## Overview

```typescript
import { CompilationService, createCompilationServiceFromEnv } from './compilation-service';

// Create service from environment
const service = createCompilationServiceFromEnv();

// Compile a contract
const result = await service.compile({
  source: contractCode,
  optimizationLevel: 'release',
});

if (result.success) {
  // Use compiled WASM
  const wasmBytes = Buffer.from(result.wasm, 'base64');
} else {
  // Handle compilation error
  console.error(result.error);
}
```

## Configuration

The compilation service requires explicit configuration of the API endpoint. There are no hardcoded defaults.

### From Environment Variable (Recommended)

```typescript
// Requires SOROBAN_COMPILE_API environment variable
const service = createCompilationServiceFromEnv();
```

Configuration via environment:
```bash
export SOROBAN_COMPILE_API=https://api.sorobancookbook.dev/v1/compile
export SOROBAN_COMPILE_TIMEOUT=30000      # optional, default: 30000
export SOROBAN_COMPILE_RETRIES=3          # optional, default: 3
```

### Explicit Configuration

```typescript
const service = new CompilationService({
  apiEndpoint: 'https://api.sorobancookbook.dev/v1/compile',
  timeout: 30000,        // milliseconds
  retries: 3,            // retry attempts
});
```

### Validation

The service validates the endpoint URL at initialization:

```typescript
// Valid URLs
new CompilationService({ apiEndpoint: 'https://api.example.com/compile' });
new CompilationService({ apiEndpoint: 'http://localhost:3000/compile' });

// Invalid URLs - throws error
new CompilationService({ apiEndpoint: 'not-a-url' });              // Not a URL
new CompilationService({ apiEndpoint: '/relative/path' });         // Relative path
new CompilationService({ apiEndpoint: '' });                       // Empty
new CompilationService({ apiEndpoint: undefined as any });         // Undefined
```

## Usage

### Basic Compilation

```typescript
const result = await service.compile({
  source: `
    #![no_std]
    use soroban_sdk::{contract, contractimpl};

    #[contract]
    pub struct HelloContract;

    #[contractimpl]
    impl HelloContract {
      pub fn hello(env: Env) -> String {
        String::from_slice(&env, "Hello, Soroban!")
      }
    }
  `,
  optimizationLevel: 'release',
  targetVersion: '21.0.0',
});

if (result.success) {
  console.log('Compilation successful!');
  console.log('WASM size:', result.wasm.length);
  console.log('Warnings:', result.warnings || []);
} else {
  console.error('Compilation failed:');
  console.error('Error:', result.error);
  if (result.line) {
    console.error(`at line ${result.line}, column ${result.column}`);
  }
  if (result.details) {
    console.error('Details:', result.details);
  }
}
```

### Error Handling

The service provides typed errors for different failure scenarios:

```typescript
const result = await service.compile({ source });

if (!result.success) {
  // Network errors
  if (result.error.includes('Cannot reach')) {
    console.error('Compilation service is unreachable');
    console.error('Details:', result.details);
  }
  
  // Timeout errors
  else if (result.error.includes('timed out')) {
    console.error('Compilation timed out');
    // Could retry with longer timeout
  }
  
  // DNS resolution errors
  else if (result.error.includes('endpoint not found')) {
    console.error('Invalid endpoint URL');
  }
  
  // Compilation errors (invalid code)
  else if (result.error.includes('Syntax error') || result.error.includes('Error')) {
    console.error('Contract has compilation errors:', result.error);
    if (result.line) {
      console.error(`Error at line ${result.line}, column ${result.column}`);
    }
  }
}
```

### Health Checks

Verify the compilation service is accessible before attempting compilation:

```typescript
const isHealthy = await service.healthCheck();

if (!isHealthy) {
  console.warn('Compilation service is not responding');
  // Could fallback to cached results or disable compilation features
} else {
  console.log('Compilation service is ready');
}
```

### Configuration Inspection

Access the current service configuration:

```typescript
const config = service.getConfig();
console.log('API Endpoint:', config.apiEndpoint);
console.log('Timeout:', config.timeout, 'ms');
console.log('Retries:', config.retries);
```

## Error Scenarios

### Missing Environment Variable

```
Error: Environment variable SOROBAN_COMPILE_API is required. Set it to your compilation service endpoint. Example: export SOROBAN_COMPILE_API=https://api.sorobancookbook.dev/v1/compile
```

**Fix:**
```bash
export SOROBAN_COMPILE_API=https://your-api.com/v1/compile
```

### Invalid Endpoint URL

```
Error: Invalid apiEndpoint URL: not-a-url. Must be a valid HTTP(S) URL.
```

**Fix:** Use a valid HTTP(S) URL
```typescript
new CompilationService({
  apiEndpoint: 'https://api.example.com/compile'  // Valid
});
```

### Cannot Reach API

```json
{
  "success": false,
  "error": "Cannot reach compilation API at https://api.example.com/compile",
  "details": "Connection refused. Verify the endpoint is running and accessible."
}
```

**Troubleshooting:**
1. Verify endpoint is running: `curl https://api.example.com/compile/health`
2. Check network connectivity: `ping api.example.com`
3. Verify firewall rules allow HTTPS outbound traffic

### Request Timeout

```json
{
  "success": false,
  "error": "Compilation request timed out",
  "details": "No response after 30000ms"
}
```

**Troubleshooting:**
1. Increase timeout: `export SOROBAN_COMPILE_TIMEOUT=60000`
2. Check compilation service performance
3. Verify network latency: `ping -c 3 api.example.com`

### DNS Resolution Failed

```json
{
  "success": false,
  "error": "Compilation API endpoint not found: https://nonexistent.example.com/compile",
  "details": "DNS resolution failed. Check the endpoint URL."
}
```

**Fix:** Verify endpoint URL is correct and domain is resolvable

## Testing

The service includes comprehensive test coverage:

```bash
# Run all compilation service tests
npm test -- compilation-service.test.ts

# Run specific test suite
npm test -- compilation-service.test.ts -t "initialization"

# Run with coverage
npm test -- compilation-service.test.ts --coverage
```

**Test Coverage:**
- Configuration validation
- Missing endpoint error handling
- Network error scenarios (ECONNREFUSED, ENOTFOUND, ETIMEDOUT)
- Successful compilation
- Retry logic
- Health checks
- Environment variable configuration
- Endpoint URL validation

See `compilation-service.test.ts` for detailed test cases.

## Integration

### React Component Example

```typescript
import { useEffect, useState } from 'react';
import { CompilationService, createCompilationServiceFromEnv } from '../services/compilation-service';

export function ContractCompiler() {
  const [service, setService] = useState<CompilationService | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [isHealthy, setIsHealthy] = useState(false);

  useEffect(() => {
    try {
      const compilationService = createCompilationServiceFromEnv();
      setService(compilationService);
      
      // Check health
      compilationService.healthCheck().then(setIsHealthy);
    } catch (err) {
      setError((err as Error).message);
    }
  }, []);

  const handleCompile = async (source: string) => {
    if (!service) {
      setError('Compilation service not initialized');
      return;
    }

    const result = await service.compile({ source, optimizationLevel: 'release' });
    
    if (result.success) {
      console.log('Compiled successfully');
    } else {
      setError(result.error);
    }
  };

  return (
    <div>
      {error && <div className="error">{error}</div>}
      {!isHealthy && <div className="warning">Compilation service unavailable</div>}
      {/* ... */}
    </div>
  );
}
```

## Related Documentation

- [Deployment Guide](../DEPLOYMENT.md) - Configure and deploy the service
- [CompilationService Tests](./compilation-service.test.ts) - Test coverage
- [Soroban Documentation](https://developers.stellar.org/docs/learn/stellar-smart-contracts)

