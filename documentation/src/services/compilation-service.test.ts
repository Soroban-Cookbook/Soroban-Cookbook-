/**
 * Tests for CompilationService
 *
 * Covers:
 * - Configuration validation
 * - Missing endpoint error handling
 * - Network error scenarios
 * - Successful compilation
 * - Retry logic
 */

import { describe, it, expect, beforeEach, vi } from 'vitest';
import axios, { AxiosError } from 'axios';
import {
  CompilationService,
  createCompilationServiceFromEnv,
  CompileResponse,
} from './compilation-service';

// Mock axios
vi.mock('axios');
const mockedAxios = axios as any;

describe('CompilationService', () => {
  const validEndpoint = 'https://api.sorobancookbook.dev/v1/compile';
  const testSource = 'contract code here';

  beforeEach(() => {
    vi.clearAllMocks();
    vi.unstubAllEnvs();
  });

  describe('initialization', () => {
    it('should create service with valid endpoint', () => {
      const service = new CompilationService({
        apiEndpoint: validEndpoint,
      });

      expect(service).toBeDefined();
      expect(service.getConfig().apiEndpoint).toBe(validEndpoint);
    });

    it('should throw error if apiEndpoint is missing', () => {
      expect(() => {
        new CompilationService({
          apiEndpoint: '',
        });
      }).toThrow(/requires apiEndpoint configuration/);
    });

    it('should throw error if apiEndpoint is undefined', () => {
      expect(() => {
        new CompilationService({
          apiEndpoint: undefined as any,
        });
      }).toThrow(/requires apiEndpoint configuration/);
    });

    it('should throw error if apiEndpoint is invalid URL', () => {
      expect(() => {
        new CompilationService({
          apiEndpoint: 'not-a-valid-url',
        });
      }).toThrow(/Invalid apiEndpoint URL/);
    });

    it('should use default timeout of 30000ms', () => {
      const service = new CompilationService({
        apiEndpoint: validEndpoint,
      });

      expect(service.getConfig().timeout).toBe(30000);
    });

    it('should allow custom timeout', () => {
      const service = new CompilationService({
        apiEndpoint: validEndpoint,
        timeout: 60000,
      });

      expect(service.getConfig().timeout).toBe(60000);
    });

    it('should use default retries of 3', () => {
      const service = new CompilationService({
        apiEndpoint: validEndpoint,
      });

      expect(service.getConfig().retries).toBe(3);
    });

    it('should allow custom retries', () => {
      const service = new CompilationService({
        apiEndpoint: validEndpoint,
        retries: 5,
      });

      expect(service.getConfig().retries).toBe(5);
    });
  });

  describe('compilation', () => {
    it('should successfully compile contract', async () => {
      const service = new CompilationService({
        apiEndpoint: validEndpoint,
      });

      const mockResponse = {
        success: true,
        wasm: 'base64encodedwasm==',
        timestamp: new Date().toISOString(),
        version: '1.0.0',
      };

      mockedAxios.create.mockReturnValue({
        post: vi.fn().mockResolvedValue({ data: mockResponse }),
      });

      const result = await service.compile({
        source: testSource,
        optimizationLevel: 'release',
      });

      expect(result.success).toBe(true);
      expect((result as any).wasm).toBe('base64encodedwasm==');
    });

    it('should return error on compilation failure', async () => {
      const service = new CompilationService({
        apiEndpoint: validEndpoint,
      });

      const mockResponse = {
        success: false,
        error: 'Syntax error in contract',
        line: 42,
        column: 10,
      };

      mockedAxios.create.mockReturnValue({
        post: vi.fn().mockResolvedValue({ data: mockResponse }),
      });

      const result = await service.compile({
        source: 'invalid code',
      });

      expect(result.success).toBe(false);
      expect((result as any).error).toContain('Syntax error');
    });
  });

  describe('network error handling', () => {
    it('should handle ECONNREFUSED with clear error message', async () => {
      const service = new CompilationService({
        apiEndpoint: 'http://localhost:9999/compile',
      });

      const mockError = {
        code: 'ECONNREFUSED',
        message: 'connect ECONNREFUSED',
      } as AxiosError;

      mockedAxios.create.mockReturnValue({
        post: vi
          .fn()
          .mockRejectedValue(mockError)
          .mockRejectedValueOnce(mockError)
          .mockRejectedValueOnce(mockError)
          .mockRejectedValueOnce(mockError),
      });

      const result = await service.compile({ source: testSource });

      expect(result.success).toBe(false);
      expect((result as any).error).toContain(
        'Cannot reach compilation API'
      );
      expect((result as any).details).toContain(
        'Connection refused'
      );
    });

    it('should handle ENOTFOUND with clear error message', async () => {
      const service = new CompilationService({
        apiEndpoint: 'https://nonexistent.example.com/compile',
      });

      const mockError = {
        code: 'ENOTFOUND',
        message: 'getaddrinfo ENOTFOUND',
      } as AxiosError;

      mockedAxios.create.mockReturnValue({
        post: vi
          .fn()
          .mockRejectedValue(mockError)
          .mockRejectedValueOnce(mockError)
          .mockRejectedValueOnce(mockError)
          .mockRejectedValueOnce(mockError),
      });

      const result = await service.compile({ source: testSource });

      expect(result.success).toBe(false);
      expect((result as any).error).toContain('endpoint not found');
      expect((result as any).details).toContain('DNS resolution');
    });

    it('should handle ETIMEDOUT with clear error message', async () => {
      const service = new CompilationService({
        apiEndpoint: validEndpoint,
        timeout: 5000,
      });

      const mockError = {
        code: 'ETIMEDOUT',
        message: 'timeout',
      } as AxiosError;

      mockedAxios.create.mockReturnValue({
        post: vi
          .fn()
          .mockRejectedValue(mockError)
          .mockRejectedValueOnce(mockError)
          .mockRejectedValueOnce(mockError)
          .mockRejectedValueOnce(mockError),
      });

      const result = await service.compile({ source: testSource });

      expect(result.success).toBe(false);
      expect((result as any).error).toContain('timed out');
    });
  });

  describe('retry logic', () => {
    it('should retry on server errors', async () => {
      const service = new CompilationService({
        apiEndpoint: validEndpoint,
        retries: 2,
      });

      const mockPost = vi
        .fn()
        .mockRejectedValueOnce({ response: { status: 503 } } as AxiosError)
        .mockResolvedValueOnce({
          data: {
            success: true,
            wasm: 'success',
            timestamp: new Date().toISOString(),
            version: '1.0.0',
          },
        });

      mockedAxios.create.mockReturnValue({
        post: mockPost,
      });

      const result = await service.compile({ source: testSource });

      expect(result.success).toBe(true);
      expect(mockPost).toHaveBeenCalledTimes(2);
    });

    it('should not retry on 4xx client errors', async () => {
      const service = new CompilationService({
        apiEndpoint: validEndpoint,
        retries: 3,
      });

      const mockPost = vi.fn().mockRejectedValue({
        response: { status: 400, data: { error: 'Bad request' } },
      } as AxiosError);

      mockedAxios.create.mockReturnValue({
        post: mockPost,
      });

      const result = await service.compile({ source: testSource });

      expect(result.success).toBe(false);
      expect(mockPost).toHaveBeenCalledTimes(1); // No retries
    });
  });

  describe('health check', () => {
    it('should return true if health endpoint is reachable', async () => {
      const service = new CompilationService({
        apiEndpoint: validEndpoint,
      });

      mockedAxios.get = vi
        .fn()
        .mockResolvedValue({ status: 200 });

      const isHealthy = await service.healthCheck();

      expect(isHealthy).toBe(true);
      expect(mockedAxios.get).toHaveBeenCalledWith(
        `${validEndpoint}/health`,
        { timeout: 5000 }
      );
    });

    it('should return false if health endpoint fails', async () => {
      const service = new CompilationService({
        apiEndpoint: validEndpoint,
      });

      mockedAxios.get = vi
        .fn()
        .mockRejectedValue(new Error('Connection failed'));

      const isHealthy = await service.healthCheck();

      expect(isHealthy).toBe(false);
    });
  });

  describe('createCompilationServiceFromEnv', () => {
    it('should create service from environment variable', () => {
      vi.stubEnv('SOROBAN_COMPILE_API', validEndpoint);

      const service = createCompilationServiceFromEnv();

      expect(service).toBeDefined();
      expect(service.getConfig().apiEndpoint).toBe(validEndpoint);
    });

    it('should throw if SOROBAN_COMPILE_API is not set', () => {
      vi.stubEnv('SOROBAN_COMPILE_API', '');

      expect(() => {
        createCompilationServiceFromEnv();
      }).toThrow(/SOROBAN_COMPILE_API.*required/);
    });

    it('should use custom timeout from environment', () => {
      vi.stubEnv('SOROBAN_COMPILE_API', validEndpoint);
      vi.stubEnv('SOROBAN_COMPILE_TIMEOUT', '60000');

      const service = createCompilationServiceFromEnv();

      expect(service.getConfig().timeout).toBe(60000);
    });

    it('should use custom retries from environment', () => {
      vi.stubEnv('SOROBAN_COMPILE_API', validEndpoint);
      vi.stubEnv('SOROBAN_COMPILE_RETRIES', '5');

      const service = createCompilationServiceFromEnv();

      expect(service.getConfig().retries).toBe(5);
    });

    it('should provide helpful error message with example', () => {
      vi.stubEnv('SOROBAN_COMPILE_API', '');

      try {
        createCompilationServiceFromEnv();
        expect.fail('Should have thrown');
      } catch (error) {
        expect((error as Error).message).toContain(
          'Example: export SOROBAN_COMPILE_API='
        );
      }
    });
  });

  describe('endpoint validation', () => {
    it('should accept HTTP URLs', () => {
      const service = new CompilationService({
        apiEndpoint: 'http://localhost:3000/compile',
      });
      expect(service).toBeDefined();
    });

    it('should accept HTTPS URLs', () => {
      const service = new CompilationService({
        apiEndpoint: 'https://api.example.com/compile',
      });
      expect(service).toBeDefined();
    });

    it('should reject invalid URLs', () => {
      const invalidUrls = [
        'not a url',
        'ftp://example.com',
        '/relative/path',
        'example.com',
      ];

      for (const url of invalidUrls) {
        expect(() => {
          new CompilationService({ apiEndpoint: url });
        }).toThrow(/Invalid apiEndpoint URL/);
      }
    });
  });
});
