/**
 * Configuration validation utilities
 */

export interface ValidationError {
  field: string;
  message: string;
  severity: 'error' | 'warning';
}

export interface ValidationResult {
  isValid: boolean;
  errors: ValidationError[];
}

/**
 * Validate confidence threshold value
 */
export function validateConfidenceThreshold(value: number): ValidationResult {
  const errors: ValidationError[] = [];

  if (isNaN(value)) {
    errors.push({
      field: 'confidence_threshold',
      message: 'Confidence threshold must be a number',
      severity: 'error',
    });
  } else if (value < 0 || value > 1) {
    errors.push({
      field: 'confidence_threshold',
      message: 'Confidence threshold must be between 0 and 1',
      severity: 'error',
    });
  } else if (value < 0.3) {
    errors.push({
      field: 'confidence_threshold',
      message: 'Very low confidence threshold may result in many false positives',
      severity: 'warning',
    });
  } else if (value > 0.95) {
    errors.push({
      field: 'confidence_threshold',
      message: 'Very high confidence threshold may miss some valid detections',
      severity: 'warning',
    });
  }

  return {
    isValid: errors.filter((e) => e.severity === 'error').length === 0,
    errors,
  };
}

/**
 * Validate transformation mode parameters
 */
export function validateTransformationParams(
  mode: string,
  params: Record<string, any>
): ValidationResult {
  const errors: ValidationError[] = [];

  switch (mode) {
    case 'HashSubstitution':
      if (!params.algorithm || !['sha256', 'md5'].includes(params.algorithm)) {
        errors.push({
          field: 'algorithm',
          message: 'Hash algorithm must be either "sha256" or "md5"',
          severity: 'error',
        });
      }
      if (params.prefix && typeof params.prefix !== 'string') {
        errors.push({
          field: 'prefix',
          message: 'Hash prefix must be a string',
          severity: 'error',
        });
      }
      break;

    case 'RedactFixedLength':
      if (params.length !== undefined) {
        if (isNaN(params.length) || params.length < 1) {
          errors.push({
            field: 'length',
            message: 'Fixed length must be a positive number',
            severity: 'error',
          });
        }
      }
      if (params.char && typeof params.char !== 'string') {
        errors.push({
          field: 'char',
          message: 'Redaction character must be a string',
          severity: 'error',
        });
      }
      break;

    case 'MaskFirstLast':
      if (params.first !== undefined) {
        if (isNaN(params.first) || params.first < 0) {
          errors.push({
            field: 'first',
            message: 'First character count must be a non-negative number',
            severity: 'error',
          });
        }
      }
      if (params.last !== undefined) {
        if (isNaN(params.last) || params.last < 0) {
          errors.push({
            field: 'last',
            message: 'Last character count must be a non-negative number',
            severity: 'error',
          });
        }
      }
      if (params.mask_char && typeof params.mask_char !== 'string') {
        errors.push({
          field: 'mask_char',
          message: 'Mask character must be a string',
          severity: 'error',
        });
      }
      break;

    case 'DatePerturbation':
      if (params.max_days !== undefined) {
        if (isNaN(params.max_days) || params.max_days < 0) {
          errors.push({
            field: 'max_days',
            message: 'Maximum days must be a non-negative number',
            severity: 'error',
          });
        }
        if (params.max_days > 365) {
          errors.push({
            field: 'max_days',
            message: 'Maximum days greater than 365 may significantly alter dates',
            severity: 'warning',
          });
        }
      }
      break;

    case 'CustomPattern':
      if (!params.pattern || typeof params.pattern !== 'string') {
        errors.push({
          field: 'pattern',
          message: 'Pattern must be a valid regex string',
          severity: 'error',
        });
      } else {
        try {
          new RegExp(params.pattern);
        } catch (e) {
          errors.push({
            field: 'pattern',
            message: 'Invalid regex pattern',
            severity: 'error',
          });
        }
      }
      if (params.replacement !== undefined && typeof params.replacement !== 'string') {
        errors.push({
          field: 'replacement',
          message: 'Replacement must be a string',
          severity: 'error',
        });
      }
      break;
  }

  return {
    isValid: errors.filter((e) => e.severity === 'error').length === 0,
    errors,
  };
}

/**
 * Validate context rules
 */
export function validateContextRules(contextRules: {
  enabled: boolean;
  context_window: number;
  sensitive_keywords: string[];
  safe_keywords: string[];
}): ValidationResult {
  const errors: ValidationError[] = [];

  if (contextRules.enabled) {
    if (isNaN(contextRules.context_window) || contextRules.context_window < 10) {
      errors.push({
        field: 'context_window',
        message: 'Context window must be at least 10 characters',
        severity: 'error',
      });
    }
    if (contextRules.context_window > 1000) {
      errors.push({
        field: 'context_window',
        message: 'Context window greater than 1000 may impact performance',
        severity: 'warning',
      });
    }

    if (contextRules.sensitive_keywords.length === 0) {
      errors.push({
        field: 'sensitive_keywords',
        message: 'No sensitive keywords defined with context-aware detection enabled',
        severity: 'warning',
      });
    }
  }

  return {
    isValid: errors.filter((e) => e.severity === 'error').length === 0,
    errors,
  };
}

/**
 * Validate exception pattern
 */
export function validateExceptionPattern(pattern: {
  name: string;
  pattern: string;
  pattern_type: 'regex' | 'exact' | 'contains';
}): ValidationResult {
  const errors: ValidationError[] = [];

  if (!pattern.name || pattern.name.trim().length === 0) {
    errors.push({
      field: 'name',
      message: 'Pattern name is required',
      severity: 'error',
    });
  }

  if (!pattern.pattern || pattern.pattern.trim().length === 0) {
    errors.push({
      field: 'pattern',
      message: 'Pattern value is required',
      severity: 'error',
    });
  } else if (pattern.pattern_type === 'regex') {
    try {
      new RegExp(pattern.pattern);
    } catch (e) {
      errors.push({
        field: 'pattern',
        message: 'Invalid regex pattern',
        severity: 'error',
      });
    }
  }

  return {
    isValid: errors.filter((e) => e.severity === 'error').length === 0,
    errors,
  };
}

/**
 * Validate complete PII configuration
 */
export function validatePIIConfiguration(config: {
  type: string;
  enabled: boolean;
  transformation: {
    mode: string;
    params: Record<string, any>;
  };
  confidenceThreshold: number;
}): ValidationResult {
  const allErrors: ValidationError[] = [];

  // Validate confidence threshold
  const confidenceResult = validateConfidenceThreshold(config.confidenceThreshold);
  allErrors.push(...confidenceResult.errors);

  // Validate transformation params
  const transformResult = validateTransformationParams(
    config.transformation.mode,
    config.transformation.params
  );
  allErrors.push(...transformResult.errors);

  // Check if PII type is enabled but has no transformation
  if (config.enabled && config.transformation.mode === 'LeaveAlone') {
    allErrors.push({
      field: 'transformation',
      message: 'PII type is enabled but transformation mode is "Leave Alone"',
      severity: 'warning',
    });
  }

  return {
    isValid: allErrors.filter((e) => e.severity === 'error').length === 0,
    errors: allErrors,
  };
}

/**
 * Validate complete configuration object
 */
export function validateCompleteConfiguration(config: {
  piiConfigs: any[];
  contextRules: any;
  exceptionPatterns: any[];
}): ValidationResult {
  const allErrors: ValidationError[] = [];

  // Validate each PII configuration
  config.piiConfigs.forEach((piiConfig, index) => {
    const result = validatePIIConfiguration(piiConfig);
    result.errors.forEach((error) => {
      allErrors.push({
        ...error,
        field: `piiConfigs[${index}].${error.field}`,
      });
    });
  });

  // Validate context rules
  const contextResult = validateContextRules(config.contextRules);
  allErrors.push(...contextResult.errors);

  // Validate exception patterns
  config.exceptionPatterns.forEach((pattern, index) => {
    const result = validateExceptionPattern(pattern);
    result.errors.forEach((error) => {
      allErrors.push({
        ...error,
        field: `exceptionPatterns[${index}].${error.field}`,
      });
    });
  });

  return {
    isValid: allErrors.filter((e) => e.severity === 'error').length === 0,
    errors: allErrors,
  };
}
