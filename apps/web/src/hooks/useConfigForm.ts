import { useState, useCallback, useEffect } from 'react';
import { validateCompleteConfiguration, ValidationResult } from '@/lib/validation';

interface PIITypeConfig {
  type: string;
  enabled: boolean;
  transformation: {
    mode: string;
    params: Record<string, any>;
  };
  confidenceThreshold: number;
}

interface ContextRules {
  enabled: boolean;
  context_window: number;
  sensitive_keywords: string[];
  safe_keywords: string[];
  pii_context_rules: Record<string, any>;
}

interface ExceptionPattern {
  id: string;
  name: string;
  pattern: string;
  pattern_type: 'regex' | 'exact' | 'contains';
  description?: string;
  enabled: boolean;
  applies_to: string[];
}

interface ConfigFormState {
  piiConfigs: PIITypeConfig[];
  contextRules: ContextRules;
  exceptionPatterns: ExceptionPattern[];
}

interface UseConfigFormOptions {
  initialConfig?: Partial<ConfigFormState>;
  autoValidate?: boolean;
}

export function useConfigForm(options: UseConfigFormOptions = {}) {
  const { initialConfig, autoValidate = true } = options;

  const [formState, setFormState] = useState<ConfigFormState>({
    piiConfigs: initialConfig?.piiConfigs || [],
    contextRules: initialConfig?.contextRules || {
      enabled: false,
      context_window: 100,
      sensitive_keywords: [],
      safe_keywords: [],
      pii_context_rules: {},
    },
    exceptionPatterns: initialConfig?.exceptionPatterns || [],
  });

  const [validation, setValidation] = useState<ValidationResult>({
    isValid: true,
    errors: [],
  });

  const [hasChanges, setHasChanges] = useState(false);
  const [isDirty, setIsDirty] = useState(false);

  // Validate form when state changes if autoValidate is enabled
  useEffect(() => {
    if (autoValidate && isDirty) {
      const result = validateCompleteConfiguration(formState);
      setValidation(result);
    }
  }, [formState, autoValidate, isDirty]);

  const updatePIIConfig = useCallback(
    (type: string, updates: Partial<PIITypeConfig>) => {
      setFormState((prev) => ({
        ...prev,
        piiConfigs: prev.piiConfigs.map((config) =>
          config.type === type ? { ...config, ...updates } : config
        ),
      }));
      setHasChanges(true);
      setIsDirty(true);
    },
    []
  );

  const updateContextRules = useCallback((updates: Partial<ContextRules>) => {
    setFormState((prev) => ({
      ...prev,
      contextRules: { ...prev.contextRules, ...updates },
    }));
    setHasChanges(true);
    setIsDirty(true);
  }, []);

  const addExceptionPattern = useCallback((pattern: ExceptionPattern) => {
    setFormState((prev) => ({
      ...prev,
      exceptionPatterns: [...prev.exceptionPatterns, pattern],
    }));
    setHasChanges(true);
    setIsDirty(true);
  }, []);

  const updateExceptionPattern = useCallback(
    (id: string, updates: Partial<ExceptionPattern>) => {
      setFormState((prev) => ({
        ...prev,
        exceptionPatterns: prev.exceptionPatterns.map((pattern) =>
          pattern.id === id ? { ...pattern, ...updates } : pattern
        ),
      }));
      setHasChanges(true);
      setIsDirty(true);
    },
    []
  );

  const removeExceptionPattern = useCallback((id: string) => {
    setFormState((prev) => ({
      ...prev,
      exceptionPatterns: prev.exceptionPatterns.filter((pattern) => pattern.id !== id),
    }));
    setHasChanges(true);
    setIsDirty(true);
  }, []);

  const resetForm = useCallback(() => {
    setFormState({
      piiConfigs: initialConfig?.piiConfigs || [],
      contextRules: initialConfig?.contextRules || {
        enabled: false,
        context_window: 100,
        sensitive_keywords: [],
        safe_keywords: [],
        pii_context_rules: {},
      },
      exceptionPatterns: initialConfig?.exceptionPatterns || [],
    });
    setHasChanges(false);
    setIsDirty(false);
    setValidation({ isValid: true, errors: [] });
  }, [initialConfig]);

  const loadConfig = useCallback((config: ConfigFormState) => {
    setFormState(config);
    setHasChanges(false);
    setIsDirty(false);
  }, []);

  const validateForm = useCallback(() => {
    const result = validateCompleteConfiguration(formState);
    setValidation(result);
    return result;
  }, [formState]);

  const getErrorsByField = useCallback(
    (field: string) => {
      return validation.errors.filter((error) => error.field.startsWith(field));
    },
    [validation.errors]
  );

  const hasFieldErrors = useCallback(
    (field: string) => {
      return getErrorsByField(field).some((error) => error.severity === 'error');
    },
    [getErrorsByField]
  );

  const getFieldWarnings = useCallback(
    (field: string) => {
      return getErrorsByField(field).filter((error) => error.severity === 'warning');
    },
    [getErrorsByField]
  );

  return {
    // State
    formState,
    validation,
    hasChanges,
    isDirty,

    // PII Config Actions
    updatePIIConfig,

    // Context Rules Actions
    updateContextRules,

    // Exception Pattern Actions
    addExceptionPattern,
    updateExceptionPattern,
    removeExceptionPattern,

    // Form Actions
    resetForm,
    loadConfig,
    validateForm,

    // Validation Helpers
    getErrorsByField,
    hasFieldErrors,
    getFieldWarnings,
  };
}
