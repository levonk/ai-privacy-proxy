/**
 * Configuration API client
 * Handles saving, loading, and managing configuration via the backend API
 */

const API_BASE_URL = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8080';

export interface ConfigAPIError {
  message: string;
  code?: string;
  details?: any;
}

export interface ConfigResponse {
  success: boolean;
  data?: any;
  error?: ConfigAPIError;
}

/**
 * Save configuration to the backend
 */
export async function saveConfiguration(config: any): Promise<ConfigResponse> {
  try {
    const response = await fetch(`${API_BASE_URL}/api/config`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
      },
      body: JSON.stringify(config),
    });

    if (!response.ok) {
      const errorData = await response.json().catch(() => ({ message: 'Unknown error' }));
      return {
        success: false,
        error: {
          message: errorData.message || 'Failed to save configuration',
          code: response.status.toString(),
        },
      };
    }

    const data = await response.json();
    return {
      success: true,
      data,
    };
  } catch (error) {
    return {
      success: false,
      error: {
        message: error instanceof Error ? error.message : 'Network error',
      },
    };
  }
}

/**
 * Load configuration from the backend
 */
export async function loadConfiguration(): Promise<ConfigResponse> {
  try {
    const response = await fetch(`${API_BASE_URL}/api/config`, {
      method: 'GET',
      headers: {
        'Content-Type': 'application/json',
      },
    });

    if (!response.ok) {
      const errorData = await response.json().catch(() => ({ message: 'Unknown error' }));
      return {
        success: false,
        error: {
          message: errorData.message || 'Failed to load configuration',
          code: response.status.toString(),
        },
      };
    }

    const data = await response.json();
    return {
      success: true,
      data,
    };
  } catch (error) {
    return {
      success: false,
      error: {
        message: error instanceof Error ? error.message : 'Network error',
      },
    };
  }
}

/**
 * Validate configuration with the backend
 */
export async function validateConfiguration(config: any): Promise<ConfigResponse> {
  try {
    const response = await fetch(`${API_BASE_URL}/api/config/validate`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
      },
      body: JSON.stringify(config),
    });

    if (!response.ok) {
      const errorData = await response.json().catch(() => ({ message: 'Unknown error' }));
      return {
        success: false,
        error: {
          message: errorData.message || 'Failed to validate configuration',
          code: response.status.toString(),
        },
      };
    }

    const data = await response.json();
    return {
      success: true,
      data,
    };
  } catch (error) {
    return {
      success: false,
      error: {
        message: error instanceof Error ? error.message : 'Network error',
      },
    };
  }
}

/**
 * Get configuration schema from the backend
 */
export async function getConfigSchema(): Promise<ConfigResponse> {
  try {
    const response = await fetch(`${API_BASE_URL}/api/config/schema`, {
      method: 'GET',
      headers: {
        'Content-Type': 'application/json',
      },
    });

    if (!response.ok) {
      const errorData = await response.json().catch(() => ({ message: 'Unknown error' }));
      return {
        success: false,
        error: {
          message: errorData.message || 'Failed to get configuration schema',
          code: response.status.toString(),
        },
      };
    }

    const data = await response.json();
    return {
      success: true,
      data,
    };
  } catch (error) {
    return {
      success: false,
      error: {
        message: error instanceof Error ? error.message : 'Network error',
      },
    };
  }
}

/**
 * Export configuration as YAML
 */
export async function exportConfigurationYAML(config: any): Promise<ConfigResponse> {
  try {
    const response = await fetch(`${API_BASE_URL}/api/config/export/yaml`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
      },
      body: JSON.stringify(config),
    });

    if (!response.ok) {
      const errorData = await response.json().catch(() => ({ message: 'Unknown error' }));
      return {
        success: false,
        error: {
          message: errorData.message || 'Failed to export configuration',
          code: response.status.toString(),
        },
      };
    }

    const yaml = await response.text();
    return {
      success: true,
      data: { yaml },
    };
  } catch (error) {
    return {
      success: false,
      error: {
        message: error instanceof Error ? error.message : 'Network error',
      },
    };
  }
}

/**
 * Import configuration from YAML
 */
export async function importConfigurationYAML(yaml: string): Promise<ConfigResponse> {
  try {
    const response = await fetch(`${API_BASE_URL}/api/config/import/yaml`, {
      method: 'POST',
      headers: {
        'Content-Type': 'text/yaml',
      },
      body: yaml,
    });

    if (!response.ok) {
      const errorData = await response.json().catch(() => ({ message: 'Unknown error' }));
      return {
        success: false,
        error: {
          message: errorData.message || 'Failed to import configuration',
          code: response.status.toString(),
        },
      };
    }

    const data = await response.json();
    return {
      success: true,
      data,
    };
  } catch (error) {
    return {
      success: false,
      error: {
        message: error instanceof Error ? error.message : 'Network error',
      },
    };
  }
}

/**
 * Get example configurations
 */
export async function getExampleConfigurations(): Promise<ConfigResponse> {
  try {
    const response = await fetch(`${API_BASE_URL}/api/config/examples`, {
      method: 'GET',
      headers: {
        'Content-Type': 'application/json',
      },
    });

    if (!response.ok) {
      const errorData = await response.json().catch(() => ({ message: 'Unknown error' }));
      return {
        success: false,
        error: {
          message: errorData.message || 'Failed to get example configurations',
          code: response.status.toString(),
        },
      };
    }

    const data = await response.json();
    return {
      success: true,
      data,
    };
  } catch (error) {
    return {
      success: false,
      error: {
        message: error instanceof Error ? error.message : 'Network error',
      },
    };
  }
}

/**
 * Load a specific example configuration
 */
export async function loadExampleConfiguration(exampleName: string): Promise<ConfigResponse> {
  try {
    const response = await fetch(`${API_BASE_URL}/api/config/examples/${exampleName}`, {
      method: 'GET',
      headers: {
        'Content-Type': 'application/json',
      },
    });

    if (!response.ok) {
      const errorData = await response.json().catch(() => ({ message: 'Unknown error' }));
      return {
        success: false,
        error: {
          message: errorData.message || 'Failed to load example configuration',
          code: response.status.toString(),
        },
      };
    }

    const data = await response.json();
    return {
      success: true,
      data,
    };
  } catch (error) {
    return {
      success: false,
      error: {
        message: error instanceof Error ? error.message : 'Network error',
      },
    };
  }
}
