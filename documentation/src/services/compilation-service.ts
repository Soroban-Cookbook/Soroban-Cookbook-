/**
 * Soroban Contract Compilation Service
 *
 * Provides typed client for interacting with the contract compilation API.
 * Requires explicit configuration of the API endpoint - no hardcoded defaults.
 */

import axios, { AxiosInstance, AxiosError } from 'axios';

/**
 * Configuration for the compilation service
 */
export interface CompilationServiceConfig {
  /**
   * Base URL for the compilation API endpoint.
   * Example: https://api.sorobancookbook.dev/v1
   * Required - must be provided at initialization.
   */
  apiEndpoint: string;

  /**
   * Request timeout in milliseconds (default: 30000)
   */
  timeout?: number;

  /**
   * Retry attempts for failed requests (default: 3)
   */
  retries?: number;
}

/**
 * Request payload for contract compilation
 */
export interface CompileRequest {
  /** Source code to compile */
  source: string;

  /** Optimization level: 'debug' | 'release' */
  optimizationLevel?: 'debug' | 'release';

  /** Target WASM version (e.g., '1.0.0') */
  targetVersion?: string;
}

/**
 * Successful compilation response
 */
export interface CompileSuccess {
  success: true;
  wasm: string; // Base64-encoded compiled WASM
  timestamp: string;
  version: string;
  warnings?: string[];
}

/**
 * Failed compilation response
 */
export interface CompileError {
  success: false;
  error: string;
  details?: string;
  line?: number;
  column?: number;
}

export type CompileResponse = CompileSuccess | CompileError;

/**
 * Service for compiling Soroban contracts
 *
 * Usage:
 * ```typescript
 * const service = new CompilationService({
 *   apiEndpoint: process.env.SOROBAN_COMPILE_API || 'http://localhost:3000/api/compile'
 * });
 *
 * const result = await service.compile({
 *   source: contractCode
 * });
 *
 * if (result.success) {
 *   console.log('Compiled WASM:', result.wasm);
 * } else {
 *   console.error('Compilation failed:', result.error);
 * }
 * ```
 */
export class CompilationService {
  private client: AxiosInstance;
  private config: Required<CompilationServiceConfig>;

  /**
   * Initialize the compilation service
   *
   * @param config Configuration with required apiEndpoint
   * @throws Error if apiEndpoint is missing or invalid
   */
  constructor(config: CompilationServiceConfig) {
    // Validate required configuration
    if (!config.apiEndpoint) {
      throw new Error(
        'CompilationService requires apiEndpoint configuration. ' +
        'Set via constructor config or environment variable SOROBAN_COMPILE_API. ' +
        'Example: https://api.sorobancookbook.dev/v1/compile'
      );
    }

    if (!this.isValidUrl(config.apiEndpoint)) {
      throw new Error(
        `Invalid apiEndpoint URL: ${config.apiEndpoint}. ` +
        'Must be a valid HTTP(S) URL.'
      );
    }

    this.config = {
      timeout: config.timeout ?? 30000,
      retries: config.retries ?? 3,
      ...config,
    };

    this.client = axios.create({
      baseURL: this.config.apiEndpoint,
      timeout: this.config.timeout,
      headers: {
        'Content-Type': 'application/json',
        'User-Agent': 'soroban-cookbook-client/1.0',
      },
    });
  }

  /**
   * Compile a Soroban contract
   *
   * @param request Compilation request with source code
   * @returns Compilation result
   * @throws Error if the endpoint is unreachable or times out
   */
  async compile(request: CompileRequest): Promise<CompileResponse> {
    return this.compileWithRetry(request, 0);
  }

  /**
   * Internal method to handle retries
   */
  private async compileWithRetry(
    request: CompileRequest,
    attempt: number
  ): Promise<CompileResponse> {
    try {
      const response = await this.client.post<CompileResponse>(
        '/compile',
        request
      );

      return response.data;
    } catch (error) {
      const axiosError = error as AxiosError;

      // Don't retry on client errors (4xx) or successful responses with errors
      if (axiosError.response?.status && axiosError.response.status < 500) {
        return this.handleClientError(axiosError);
      }

      // Retry on server errors (5xx) and network errors
      if (attempt < this.config.retries) {
        const delayMs = Math.min(1000 * Math.pow(2, attempt), 10000);
        await new Promise(resolve => setTimeout(resolve, delayMs));
        return this.compileWithRetry(request, attempt + 1);
      }

      return this.handleNetworkError(axiosError);
    }
  }

  /**
   * Handle client-side errors (4xx responses)
   */
  private handleClientError(error: AxiosError): CompileError {
    const data = error.response?.data as any;

    if (typeof data === 'object' && 'success' in data && !data.success) {
      return data as CompileError;
    }

    return {
      success: false,
      error: `Compilation API returned error: ${error.response?.status}`,
      details: JSON.stringify(data),
    };
  }

  /**
   * Handle network errors (timeouts, unreachable, etc.)
   */
  private handleNetworkError(error: AxiosError): CompileError {
    if (error.code === 'ECONNREFUSED') {
      return {
        success: false,
        error: `Cannot reach compilation API at ${this.config.apiEndpoint}`,
        details:
          'Connection refused. Verify the endpoint is running and accessible.',
      };
    }

    if (error.code === 'ENOTFOUND') {
      return {
        success: false,
        error: `Compilation API endpoint not found: ${this.config.apiEndpoint}`,
        details: 'DNS resolution failed. Check the endpoint URL.',
      };
    }

    if (error.code === 'ETIMEDOUT' || error.code === 'ECONNABORTED') {
      return {
        success: false,
        error: 'Compilation request timed out',
        details: `No response after ${this.config.timeout}ms`,
      };
    }

    return {
      success: false,
      error: error.message || 'Unknown error during compilation',
      details: error.code,
    };
  }

  /**
   * Validate URL format
   */
  private isValidUrl(url: string): boolean {
    try {
      new URL(url);
      return true;
    } catch {
      return false;
    }
  }

  /**
   * Check if the compilation service is reachable
   *
   * @returns true if the service is accessible
   */
  async healthCheck(): Promise<boolean> {
    try {
      const response = await axios.get(
        `${this.config.apiEndpoint}/health`,
        { timeout: 5000 }
      );
      return response.status === 200;
    } catch {
      return false;
    }
  }

  /**
   * Get service information
   */
  getConfig(): Readonly<CompilationServiceConfig> {
    return {
      apiEndpoint: this.config.apiEndpoint,
      timeout: this.config.timeout,
      retries: this.config.retries,
    };
  }
}

/**
 * Factory function to create a compilation service from environment
 *
 * @returns CompilationService instance or error
 * @throws Error if SOROBAN_COMPILE_API environment variable is not set
 */
export function createCompilationServiceFromEnv(): CompilationService {
  const endpoint = process.env.SOROBAN_COMPILE_API;

  if (!endpoint) {
    throw new Error(
      'Environment variable SOROBAN_COMPILE_API is required. ' +
      'Set it to your compilation service endpoint. ' +
      'Example: export SOROBAN_COMPILE_API=https://api.sorobancookbook.dev/v1/compile'
    );
  }

  return new CompilationService({
    apiEndpoint: endpoint,
    timeout: parseInt(process.env.SOROBAN_COMPILE_TIMEOUT || '30000'),
    retries: parseInt(process.env.SOROBAN_COMPILE_RETRIES || '3'),
  });
}
