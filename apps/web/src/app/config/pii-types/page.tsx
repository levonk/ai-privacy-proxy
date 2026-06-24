'use client';

import { useState } from 'react';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Slider } from '@/components/ui/slider';
import { Switch } from '@/components/ui/switch';
import { Textarea } from '@/components/ui/textarea';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { Badge } from '@/components/ui/badge';

// PII Types based on the Rust implementation
const PII_TYPES = [
  'Email',
  'Phone',
  'SSN',
  'CreditCard',
  'BankAccount',
  'Date',
  'IPAddress',
  'URL',
  'LicensePlate',
  'Passport',
  'DriverLicense',
  'TaxID',
  'MedicalRecord',
  'InsuranceNumber',
  'Username',
  'Password',
  'APIKey',
  'Token',
  'Certificate',
  'Biometric',
  'Location',
  'Other',
] as const;

// Transformation modes
const TRANSFORMATION_MODES = [
  'LeaveAlone',
  'HashSubstitution',
  'RedactSameLength',
  'RedactFixedLength',
  'MaskFirstLast',
  'DatePerturbation',
  'CustomPattern',
] as const;

type PIIType = typeof PII_TYPES[number];
type TransformationMode = typeof TRANSFORMATION_MODES[number];

interface PIITransformationConfig {
  mode: TransformationMode;
  params: Record<string, any>;
}

interface PIITypeConfig {
  type: PIIType;
  enabled: boolean;
  transformation: PIITransformationConfig;
  confidenceThreshold: number;
}

export default function PIITypesPage() {
  const [configs, setConfigs] = useState<PIITypeConfig[]>(
    PII_TYPES.map((type) => ({
      type,
      enabled: true,
      transformation: {
        mode: 'RedactSameLength',
        params: {},
      },
      confidenceThreshold: 0.7,
    }))
  );

  const [selectedType, setSelectedType] = useState<PIIType>('Email');
  const [showPreview, setShowPreview] = useState(false);
  const [hasChanges, setHasChanges] = useState(false);

  const selectedConfig = configs.find((c) => c.type === selectedType);

  const updateConfig = (type: PIIType, updates: Partial<PIITypeConfig>) => {
    setConfigs((prev) =>
      prev.map((c) => (c.type === type ? { ...c, ...updates } : c))
    );
    setHasChanges(true);
  };

  const handleSave = async () => {
    // TODO: Implement API call to save configuration
    console.log('Saving configuration:', configs);
    setHasChanges(false);
  };

  const handleReset = () => {
    // TODO: Reset to default configuration
    setHasChanges(false);
  };

  const handleExport = () => {
    const dataStr = JSON.stringify(configs, null, 2);
    const dataBlob = new Blob([dataStr], { type: 'application/json' });
    const url = URL.createObjectURL(dataBlob);
    const link = document.createElement('a');
    link.href = url;
    link.download = 'pii-config.json';
    link.click();
  };

  const handleImport = (event: React.ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0];
    if (file) {
      const reader = new FileReader();
      reader.onload = (e) => {
        try {
          const imported = JSON.parse(e.target?.result as string);
          setConfigs(imported);
          setHasChanges(true);
        } catch (error) {
          console.error('Failed to import configuration:', error);
        }
      };
      reader.readAsText(file);
    }
  };

  return (
    <div className="container mx-auto px-4 py-8">
      <div className="flex items-center justify-between mb-6">
        <div>
          <h1 className="text-3xl font-bold mb-2">PII Type Configuration</h1>
          <p className="text-gray-600">Configure transformation rules and confidence thresholds for each PII type</p>
        </div>
        <div className="flex gap-2">
          <Button variant="outline" onClick={handleReset} disabled={!hasChanges}>
            <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="mr-2"><path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 12"/><path d="M3 3v9h9"/></svg>
            Reset
          </Button>
          <Button variant="outline" onClick={handleExport}>
            <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="mr-2"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" x2="12" y1="15" y2="3"/></svg>
            Export
          </Button>
          <Button variant="outline" onClick={() => document.getElementById('import-input')?.click()}>
            <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="mr-2"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="17 8 12 3 7 8"/><line x1="12" x2="12" y1="3" y2="15"/></svg>
            Import
          </Button>
          <input
            id="import-input"
            type="file"
            accept=".json"
            className="hidden"
            onChange={handleImport}
          />
          <Button onClick={handleSave} disabled={!hasChanges}>
            <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="mr-2"><path d="M19 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h11l5 5v11a2 2 0 0 1-2 2z"/><polyline points="17 21 17 13 7 13 7 21"/><polyline points="7 3 7 8 15 8"/></svg>
            Save
          </Button>
        </div>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
        {/* PII Type Selector */}
        <Card className="lg:col-span-1">
          <CardHeader>
            <CardTitle>PII Types</CardTitle>
            <CardDescription>Select a PII type to configure</CardDescription>
          </CardHeader>
          <CardContent>
            <div className="space-y-2">
              {configs.map((config) => (
                <div
                  key={config.type}
                  className={`p-3 rounded-lg border cursor-pointer transition-colors ${
                    selectedType === config.type
                      ? 'bg-primary/10 border-primary'
                      : 'hover:bg-gray-50'
                  }`}
                  onClick={() => setSelectedType(config.type)}
                >
                  <div className="flex items-center justify-between">
                    <span className="font-medium">{config.type}</span>
                    <Switch
                      checked={config.enabled}
                      onCheckedChange={(checked) =>
                        updateConfig(config.type, { enabled: checked })
                      }
                      onClick={(e) => e.stopPropagation()}
                    />
                  </div>
                  <div className="mt-2 flex items-center gap-2">
                    <Badge variant="outline">{config.transformation.mode}</Badge>
                    <Badge variant="secondary">
                      {(config.confidenceThreshold * 100).toFixed(0)}%
                    </Badge>
                  </div>
                </div>
              ))}
            </div>
          </CardContent>
        </Card>

        {/* Configuration Editor */}
        <Card className="lg:col-span-2">
          <CardHeader>
            <div className="flex items-center justify-between">
              <div>
                <CardTitle>{selectedType} Configuration</CardTitle>
                <CardDescription>
                  Configure transformation and detection settings
                </CardDescription>
              </div>
              <Button
                variant="outline"
                size="sm"
                onClick={() => setShowPreview(!showPreview)}
              >
                <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="mr-2"><path d="M2 12s3-7 10-7 10 7 10 7-3 7-10 7-10-7-10-7Z"/><circle cx="12" cy="12" r="3"/></svg>
                {showPreview ? 'Hide' : 'Show'} Preview
              </Button>
            </div>
          </CardHeader>
          <CardContent>
            {selectedConfig && (
              <Tabs defaultValue="transformation" className="w-full">
                <TabsList className="grid w-full grid-cols-3">
                  <TabsTrigger value="transformation">Transformation</TabsTrigger>
                  <TabsTrigger value="confidence">Confidence</TabsTrigger>
                  <TabsTrigger value="advanced">Advanced</TabsTrigger>
                </TabsList>

                <TabsContent value="transformation" className="space-y-4">
                  <div className="space-y-2">
                    <Label>Transformation Mode</Label>
                    <Select
                      value={selectedConfig.transformation.mode}
                      onValueChange={(value: TransformationMode) =>
                        updateConfig(selectedType, {
                          transformation: {
                            ...selectedConfig.transformation,
                            mode: value,
                          },
                        })
                      }
                    >
                      <SelectTrigger>
                        <SelectValue />
                      </SelectTrigger>
                      <SelectContent>
                        {TRANSFORMATION_MODES.map((mode) => (
                          <SelectItem key={mode} value={mode}>
                            {mode}
                          </SelectItem>
                        ))}
                      </SelectContent>
                    </Select>
                  </div>

                  {/* Mode-specific parameters */}
                  {selectedConfig.transformation.mode === 'HashSubstitution' && (
                    <div className="space-y-4 p-4 bg-gray-50 rounded-lg">
                      <div className="space-y-2">
                        <Label>Hash Algorithm</Label>
                        <Select
                          value={selectedConfig.transformation.params.algorithm || 'sha256'}
                          onValueChange={(value) =>
                            updateConfig(selectedType, {
                              transformation: {
                                ...selectedConfig.transformation,
                                params: {
                                  ...selectedConfig.transformation.params,
                                  algorithm: value,
                                },
                              },
                            })
                          }
                        >
                          <SelectTrigger>
                            <SelectValue />
                          </SelectTrigger>
                          <SelectContent>
                            <SelectItem value="sha256">SHA-256</SelectItem>
                            <SelectItem value="md5">MD5</SelectItem>
                          </SelectContent>
                        </Select>
                      </div>
                      <div className="space-y-2">
                        <Label>Hash Prefix</Label>
                        <Input
                          value={selectedConfig.transformation.params.prefix || 'HASH_'}
                          onChange={(e) =>
                            updateConfig(selectedType, {
                              transformation: {
                                ...selectedConfig.transformation,
                                params: {
                                  ...selectedConfig.transformation.params,
                                  prefix: e.target.value,
                                },
                              },
                            })
                          }
                        />
                      </div>
                    </div>
                  )}

                  {selectedConfig.transformation.mode === 'RedactFixedLength' && (
                    <div className="space-y-4 p-4 bg-gray-50 rounded-lg">
                      <div className="space-y-2">
                        <Label>Redaction Character</Label>
                        <Input
                          value={selectedConfig.transformation.params.char || '*'}
                          onChange={(e) =>
                            updateConfig(selectedType, {
                              transformation: {
                                ...selectedConfig.transformation,
                                params: {
                                  ...selectedConfig.transformation.params,
                                  char: e.target.value,
                                },
                              },
                            })
                          }
                          maxLength={1}
                        />
                      </div>
                      <div className="space-y-2">
                        <Label>Fixed Length</Label>
                        <Input
                          type="number"
                          value={selectedConfig.transformation.params.length || 8}
                          onChange={(e) =>
                            updateConfig(selectedType, {
                              transformation: {
                                ...selectedConfig.transformation,
                                params: {
                                  ...selectedConfig.transformation.params,
                                  length: parseInt(e.target.value),
                                },
                              },
                            })
                          }
                        />
                      </div>
                    </div>
                  )}

                  {selectedConfig.transformation.mode === 'MaskFirstLast' && (
                    <div className="space-y-4 p-4 bg-gray-50 rounded-lg">
                      <div className="space-y-2">
                        <Label>Show First N Characters</Label>
                        <Input
                          type="number"
                          value={selectedConfig.transformation.params.first || 2}
                          onChange={(e) =>
                            updateConfig(selectedType, {
                              transformation: {
                                ...selectedConfig.transformation,
                                params: {
                                  ...selectedConfig.transformation.params,
                                  first: parseInt(e.target.value),
                                },
                              },
                            })
                          }
                        />
                      </div>
                      <div className="space-y-2">
                        <Label>Show Last N Characters</Label>
                        <Input
                          type="number"
                          value={selectedConfig.transformation.params.last || 2}
                          onChange={(e) =>
                            updateConfig(selectedType, {
                              transformation: {
                                ...selectedConfig.transformation,
                                params: {
                                  ...selectedConfig.transformation.params,
                                  last: parseInt(e.target.value),
                                },
                              },
                            })
                          }
                        />
                      </div>
                      <div className="space-y-2">
                        <Label>Mask Character</Label>
                        <Input
                          value={selectedConfig.transformation.params.mask_char || '*'}
                          onChange={(e) =>
                            updateConfig(selectedType, {
                              transformation: {
                                ...selectedConfig.transformation,
                                params: {
                                  ...selectedConfig.transformation.params,
                                  mask_char: e.target.value,
                                },
                              },
                            })
                          }
                          maxLength={1}
                        />
                      </div>
                    </div>
                  )}

                  {selectedConfig.transformation.mode === 'DatePerturbation' && (
                    <div className="space-y-4 p-4 bg-gray-50 rounded-lg">
                      <div className="flex items-center space-x-2">
                        <Switch
                          id="preserve-year"
                          checked={selectedConfig.transformation.params.preserve_year !== false}
                          onCheckedChange={(checked) =>
                            updateConfig(selectedType, {
                              transformation: {
                                ...selectedConfig.transformation,
                                params: {
                                  ...selectedConfig.transformation.params,
                                  preserve_year: checked,
                                },
                              },
                            })
                          }
                        />
                        <Label htmlFor="preserve-year">Preserve Year</Label>
                      </div>
                      <div className="space-y-2">
                        <Label>Maximum Days to Perturb</Label>
                        <Input
                          type="number"
                          value={selectedConfig.transformation.params.max_days || 30}
                          onChange={(e) =>
                            updateConfig(selectedType, {
                              transformation: {
                                ...selectedConfig.transformation,
                                params: {
                                  ...selectedConfig.transformation.params,
                                  max_days: parseInt(e.target.value),
                                },
                              },
                            })
                          }
                        />
                      </div>
                    </div>
                  )}

                  {selectedConfig.transformation.mode === 'CustomPattern' && (
                    <div className="space-y-4 p-4 bg-gray-50 rounded-lg">
                      <div className="space-y-2">
                        <Label>Regex Pattern</Label>
                        <Textarea
                          value={selectedConfig.transformation.params.pattern || ''}
                          onChange={(e) =>
                            updateConfig(selectedType, {
                              transformation: {
                                ...selectedConfig.transformation,
                                params: {
                                  ...selectedConfig.transformation.params,
                                  pattern: e.target.value,
                                },
                              },
                            })
                          }
                          placeholder="Enter regex pattern..."
                        />
                      </div>
                      <div className="space-y-2">
                        <Label>Replacement String</Label>
                        <Input
                          value={selectedConfig.transformation.params.replacement || ''}
                          onChange={(e) =>
                            updateConfig(selectedType, {
                              transformation: {
                                ...selectedConfig.transformation,
                                params: {
                                  ...selectedConfig.transformation.params,
                                  replacement: e.target.value,
                                },
                              },
                            })
                          }
                          placeholder="Enter replacement..."
                        />
                      </div>
                    </div>
                  )}
                </TabsContent>

                <TabsContent value="confidence" className="space-y-4">
                  <div className="space-y-2">
                    <Label>
                      Confidence Threshold: {(selectedConfig.confidenceThreshold * 100).toFixed(0)}%
                    </Label>
                    <Slider
                      value={[selectedConfig.confidenceThreshold * 100]}
                      onValueChange={([value]) =>
                        updateConfig(selectedType, {
                          confidenceThreshold: value / 100,
                        })
                      }
                      min={0}
                      max={100}
                      step={5}
                      className="w-full"
                    />
                    <p className="text-sm text-gray-600">
                      Minimum confidence score to consider a detection valid
                    </p>
                  </div>
                </TabsContent>

                <TabsContent value="advanced" className="space-y-4">
                  <div className="space-y-2">
                    <Label>Description</Label>
                    <Textarea
                      placeholder="Add notes about this PII type configuration..."
                      className="min-h-[100px]"
                    />
                  </div>
                  <div className="space-y-2">
                    <Label>Tags</Label>
                    <Input placeholder="Add tags (comma-separated)" />
                  </div>
                </TabsContent>
              </Tabs>
            )}
          </CardContent>
        </Card>
      </div>

      {/* Preview Panel */}
      {showPreview && selectedConfig && (
        <Card className="mt-6">
          <CardHeader>
            <CardTitle>Configuration Preview</CardTitle>
            <CardDescription>JSON representation of the current configuration</CardDescription>
          </CardHeader>
          <CardContent>
            <pre className="bg-gray-900 text-gray-100 p-4 rounded-lg overflow-x-auto">
              {JSON.stringify(selectedConfig, null, 2)}
            </pre>
          </CardContent>
        </Card>
      )}
    </div>
  );
}
