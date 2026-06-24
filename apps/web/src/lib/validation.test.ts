import {
  validateConfidenceThreshold,
  validateTransformationParams,
  validateContextRules,
  validateExceptionPattern,
  validatePIIConfiguration,
  validateCompleteConfiguration,
} from './validation';

describe('Validation Functions', () => {
  describe('validateConfidenceThreshold', () => {
    it('validates correct threshold', () => {
      const result = validateConfidenceThreshold(0.7);
      expect(result.isValid).toBe(true);
      expect(result.errors).toHaveLength(0);
    });

    it('rejects NaN', () => {
      const result = validateConfidenceThreshold(NaN);
      expect(result.isValid).toBe(false);
      expect(result.errors).toHaveLength(1);
      expect(result.errors[0].severity).toBe('error');
    });

    it('rejects values below 0', () => {
      const result = validateConfidenceThreshold(-0.1);
      expect(result.isValid).toBe(false);
      expect(result.errors[0].field).toBe('confidence_threshold');
    });

    it('rejects values above 1', () => {
      const result = validateConfidenceThreshold(1.5);
      expect(result.isValid).toBe(false);
      expect(result.errors[0].field).toBe('confidence_threshold');
    });

    it('warns about very low thresholds', () => {
      const result = validateConfidenceThreshold(0.2);
      expect(result.isValid).toBe(true);
      expect(result.errors).toHaveLength(1);
      expect(result.errors[0].severity).toBe('warning');
    });

    it('warns about very high thresholds', () => {
      const result = validateConfidenceThreshold(0.98);
      expect(result.isValid).toBe(true);
      expect(result.errors).toHaveLength(1);
      expect(result.errors[0].severity).toBe('warning');
    });
  });

  describe('validateTransformationParams', () => {
    it('validates LeaveAlone mode', () => {
      const result = validateTransformationParams('LeaveAlone', {});
      expect(result.isValid).toBe(true);
    });

    it('validates HashSubstitution with valid params', () => {
      const result = validateTransformationParams('HashSubstitution', {
        algorithm: 'sha256',
        prefix: 'HASH_',
      });
      expect(result.isValid).toBe(true);
    });

    it('rejects invalid hash algorithm', () => {
      const result = validateTransformationParams('HashSubstitution', {
        algorithm: 'invalid',
      });
      expect(result.isValid).toBe(false);
      expect(result.errors[0].field).toBe('algorithm');
    });

    it('validates RedactFixedLength with valid params', () => {
      const result = validateTransformationParams('RedactFixedLength', {
        length: 8,
        char: '*',
      });
      expect(result.isValid).toBe(true);
    });

    it('rejects negative fixed length', () => {
      const result = validateTransformationParams('RedactFixedLength', {
        length: -1,
      });
      expect(result.isValid).toBe(false);
    });

    it('validates CustomPattern with valid regex', () => {
      const result = validateTransformationParams('CustomPattern', {
        pattern: '@example\\.com$',
        replacement: '[REDACTED]',
      });
      expect(result.isValid).toBe(true);
    });

    it('rejects invalid regex pattern', () => {
      const result = validateTransformationParams('CustomPattern', {
        pattern: '[invalid(',
      });
      expect(result.isValid).toBe(false);
      expect(result.errors[0].field).toBe('pattern');
    });
  });

  describe('validateContextRules', () => {
    it('validates disabled context rules', () => {
      const result = validateContextRules({
        enabled: false,
        context_window: 100,
        sensitive_keywords: [],
        safe_keywords: [],
      });
      expect(result.isValid).toBe(true);
    });

    it('validates enabled context rules with valid params', () => {
      const result = validateContextRules({
        enabled: true,
        context_window: 100,
        sensitive_keywords: ['password', 'secret'],
        safe_keywords: ['example', 'test'],
      });
      expect(result.isValid).toBe(true);
    });

    it('rejects context window below minimum', () => {
      const result = validateContextRules({
        enabled: true,
        context_window: 5,
        sensitive_keywords: ['password'],
        safe_keywords: [],
      });
      expect(result.isValid).toBe(false);
      expect(result.errors[0].field).toBe('context_window');
    });

    it('warns about no sensitive keywords when enabled', () => {
      const result = validateContextRules({
        enabled: true,
        context_window: 100,
        sensitive_keywords: [],
        safe_keywords: ['example'],
      });
      expect(result.isValid).toBe(true);
      expect(result.errors[0].severity).toBe('warning');
    });
  });

  describe('validateExceptionPattern', () => {
    it('validates valid pattern', () => {
      const result = validateExceptionPattern({
        name: 'Test Pattern',
        pattern: '@example\\.com$',
        pattern_type: 'regex',
      });
      expect(result.isValid).toBe(true);
    });

    it('rejects missing name', () => {
      const result = validateExceptionPattern({
        name: '',
        pattern: '@example\\.com$',
        pattern_type: 'regex',
      });
      expect(result.isValid).toBe(false);
      expect(result.errors[0].field).toBe('name');
    });

    it('rejects missing pattern', () => {
      const result = validateExceptionPattern({
        name: 'Test Pattern',
        pattern: '',
        pattern_type: 'regex',
      });
      expect(result.isValid).toBe(false);
      expect(result.errors[0].field).toBe('pattern');
    });

    it('rejects invalid regex for regex type', () => {
      const result = validateExceptionPattern({
        name: 'Test Pattern',
        pattern: '[invalid(',
        pattern_type: 'regex',
      });
      expect(result.isValid).toBe(false);
      expect(result.errors[0].field).toBe('pattern');
    });
  });

  describe('validatePIIConfiguration', () => {
    it('validates complete valid configuration', () => {
      const result = validatePIIConfiguration({
        type: 'Email',
        enabled: true,
        transformation: {
          mode: 'RedactSameLength',
          params: {},
        },
        confidenceThreshold: 0.7,
      });
      expect(result.isValid).toBe(true);
    });

    it('warns about enabled PII with LeaveAlone mode', () => {
      const result = validatePIIConfiguration({
        type: 'Email',
        enabled: true,
        transformation: {
          mode: 'LeaveAlone',
          params: {},
        },
        confidenceThreshold: 0.7,
      });
      expect(result.isValid).toBe(true);
      expect(result.errors.some(e => e.field === 'transformation')).toBe(true);
    });
  });

  describe('validateCompleteConfiguration', () => {
    it('validates complete configuration', () => {
      const result = validateCompleteConfiguration({
        piiConfigs: [
          {
            type: 'Email',
            enabled: true,
            transformation: {
              mode: 'RedactSameLength',
              params: {},
            },
            confidenceThreshold: 0.7,
          },
        ],
        contextRules: {
          enabled: false,
          context_window: 100,
          sensitive_keywords: [],
          safe_keywords: [],
        },
        exceptionPatterns: [],
      });
      expect(result.isValid).toBe(true);
    });

    it('aggregates errors from all sections', () => {
      const result = validateCompleteConfiguration({
        piiConfigs: [
          {
            type: 'Email',
            enabled: true,
            transformation: {
              mode: 'RedactSameLength',
              params: {},
            },
            confidenceThreshold: 1.5, // Invalid
          },
        ],
        contextRules: {
          enabled: true,
          context_window: 5, // Invalid
          sensitive_keywords: [],
          safe_keywords: [],
        },
        exceptionPatterns: [
          {
            name: '', // Invalid
            pattern: '',
            pattern_type: 'regex',
            enabled: true,
            applies_to: [],
          },
        ],
      });
      expect(result.isValid).toBe(false);
      expect(result.errors.length).toBeGreaterThan(0);
    });
  });
});
