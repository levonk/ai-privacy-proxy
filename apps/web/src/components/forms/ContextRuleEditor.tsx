import { useState } from 'react';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Textarea } from '@/components/ui/textarea';
import { Switch } from '@/components/ui/switch';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';

interface ContextRule {
  required_context: string[];
  forbidden_context: string[];
  boost_keywords: string[];
}

interface ContextRules {
  enabled: boolean;
  context_window: number;
  sensitive_keywords: string[];
  safe_keywords: string[];
  pii_context_rules: Record<string, ContextRule>;
}

interface ContextRuleEditorProps {
  value: ContextRules;
  onChange: (value: ContextRules) => void;
  piiTypes?: string[];
}

export function ContextRuleEditor({
  value,
  onChange,
  piiTypes = [],
}: ContextRuleEditorProps) {
  const [selectedPIIType, setSelectedPIIType] = useState<string | null>(
    piiTypes.length > 0 ? piiTypes[0] : null
  );

  const addKeyword = (type: 'sensitive' | 'safe', keyword: string) => {
    if (!keyword.trim()) return;
    
    const key = type === 'sensitive' ? 'sensitive_keywords' : 'safe_keywords';
    onChange({
      ...value,
      [key]: [...value[key], keyword.trim()],
    });
  };

  const removeKeyword = (type: 'sensitive' | 'safe', index: number) => {
    const key = type === 'sensitive' ? 'sensitive_keywords' : 'safe_keywords';
    onChange({
      ...value,
      [key]: value[key].filter((_, i) => i !== index),
    });
  };

  const updatePIIContextRule = (piiType: string, updates: Partial<ContextRule>) => {
    onChange({
      ...value,
      pii_context_rules: {
        ...value.pii_context_rules,
        [piiType]: {
          ...value.pii_context_rules[piiType],
          ...updates,
        },
      },
    });
  };

  const addPIIContextItem = (
    piiType: string,
    field: 'required_context' | 'forbidden_context' | 'boost_keywords',
    item: string
  ) => {
    if (!item.trim()) return;
    
    const currentRule = value.pii_context_rules[piiType] || {
      required_context: [],
      forbidden_context: [],
      boost_keywords: [],
    };
    
    updatePIIContextRule(piiType, {
      [field]: [...currentRule[field], item.trim()],
    });
  };

  const removePIIContextItem = (
    piiType: string,
    field: 'required_context' | 'forbidden_context' | 'boost_keywords',
    index: number
  ) => {
    const currentRule = value.pii_context_rules[piiType];
    if (!currentRule) return;
    
    updatePIIContextRule(piiType, {
      [field]: currentRule[field].filter((_, i) => i !== index),
    });
  };

  return (
    <div className="space-y-6">
      {/* Global Context Settings */}
      <Card>
        <CardHeader>
          <CardTitle>Global Context Settings</CardTitle>
          <CardDescription>Configure context-aware detection behavior</CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          <div className="flex items-center space-x-2">
            <Switch
              id="context-enabled"
              checked={value.enabled}
              onCheckedChange={(checked) => onChange({ ...value, enabled: checked })}
            />
            <Label htmlFor="context-enabled">Enable Context-Aware Detection</Label>
          </div>

          <div className="space-y-2">
            <Label htmlFor="context-window">Context Window Size (characters)</Label>
            <Input
              id="context-window"
              type="number"
              value={value.context_window}
              onChange={(e) =>
                onChange({ ...value, context_window: parseInt(e.target.value) || 100 })
              }
              min={10}
              max={1000}
            />
          </div>
        </CardContent>
      </Card>

      {/* Sensitive Keywords */}
      <Card>
        <CardHeader>
          <CardTitle>Sensitive Keywords</CardTitle>
          <CardDescription>Keywords that indicate higher sensitivity</CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          <div className="flex flex-wrap gap-2">
            {value.sensitive_keywords.map((keyword, index) => (
              <Badge key={index} variant="destructive" className="gap-1">
                {keyword}
                <button
                  onClick={() => removeKeyword('sensitive', index)}
                  className="ml-1 hover:text-red-200"
                >
                  <svg xmlns="http://www.w3.org/2000/svg" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>
                </button>
              </Badge>
            ))}
          </div>
          <div className="flex gap-2">
            <Input
              placeholder="Add sensitive keyword..."
              onKeyPress={(e) => {
                if (e.key === 'Enter') {
                  addKeyword('sensitive', e.currentTarget.value);
                  e.currentTarget.value = '';
                }
              }}
            />
            <Button
              onClick={() => {
                const input = document.querySelector(
                  'input[placeholder="Add sensitive keyword..."]'
                ) as HTMLInputElement;
                if (input) {
                  addKeyword('sensitive', input.value);
                  input.value = '';
                }
              }}
            >
              <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M5 12h14"/><path d="M12 5v14"/></svg>
            </Button>
          </div>
        </CardContent>
      </Card>

      {/* Safe Keywords */}
      <Card>
        <CardHeader>
          <CardTitle>Safe Keywords</CardTitle>
          <CardDescription>Keywords that indicate false positives</CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          <div className="flex flex-wrap gap-2">
            {value.safe_keywords.map((keyword, index) => (
              <Badge key={index} variant="secondary" className="gap-1">
                {keyword}
                <button
                  onClick={() => removeKeyword('safe', index)}
                  className="ml-1 hover:text-gray-200"
                >
                  <svg xmlns="http://www.w3.org/2000/svg" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>
                </button>
              </Badge>
            ))}
          </div>
          <div className="flex gap-2">
            <Input
              placeholder="Add safe keyword..."
              onKeyPress={(e) => {
                if (e.key === 'Enter') {
                  addKeyword('safe', e.currentTarget.value);
                  e.currentTarget.value = '';
                }
              }}
            />
            <Button
              onClick={() => {
                const input = document.querySelector(
                  'input[placeholder="Add safe keyword..."]'
                ) as HTMLInputElement;
                if (input) {
                  addKeyword('safe', input.value);
                  input.value = '';
                }
              }}
            >
              <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M5 12h14"/><path d="M12 5v14"/></svg>
            </Button>
          </div>
        </CardContent>
      </Card>

      {/* Per-PII-Type Context Rules */}
      {piiTypes.length > 0 && (
        <Card>
          <CardHeader>
            <CardTitle>Per-PII-Type Context Rules</CardTitle>
            <CardDescription>Configure context rules for specific PII types</CardDescription>
          </CardHeader>
          <CardContent className="space-y-4">
            <div className="space-y-2">
              <Label>Select PII Type</Label>
              <div className="flex flex-wrap gap-2">
                {piiTypes.map((type) => (
                  <Badge
                    key={type}
                    variant={selectedPIIType === type ? 'default' : 'outline'}
                    className="cursor-pointer"
                    onClick={() => setSelectedPIIType(type)}
                  >
                    {type}
                  </Badge>
                ))}
              </div>
            </div>

            {selectedPIIType && (
              <div className="space-y-4 pt-4 border-t">
                <h4 className="font-medium">{selectedPIIType} Context Rules</h4>
                
                <div className="space-y-2">
                  <Label>Required Context</Label>
                  <div className="flex flex-wrap gap-2">
                    {value.pii_context_rules[selectedPIIType]?.required_context.map(
                      (item, index) => (
                        <Badge key={index} variant="outline" className="gap-1">
                          {item}
                          <button
                            onClick={() =>
                              removePIIContextItem(selectedPIIType, 'required_context', index)
                            }
                            className="ml-1 hover:text-gray-200"
                          >
                            <svg xmlns="http://www.w3.org/2000/svg" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>
                          </button>
                        </Badge>
                      )
                    )}
                  </div>
                  <div className="flex gap-2">
                    <Input
                      placeholder="Add required context..."
                      onKeyPress={(e) => {
                        if (e.key === 'Enter') {
                          addPIIContextItem(selectedPIIType, 'required_context', e.currentTarget.value);
                          e.currentTarget.value = '';
                        }
                      }}
                    />
                    <Button
                      onClick={() => {
                        const input = document.querySelector(
                          'input[placeholder="Add required context..."]'
                        ) as HTMLInputElement;
                        if (input) {
                          addPIIContextItem(selectedPIIType, 'required_context', input.value);
                          input.value = '';
                        }
                      }}
                    >
                      <Plus className="h-4 w-4" />
                    </Button>
                  </div>
                </div>

                <div className="space-y-2">
                  <Label>Forbidden Context</Label>
                  <div className="flex flex-wrap gap-2">
                    {value.pii_context_rules[selectedPIIType]?.forbidden_context.map(
                      (item, index) => (
                        <Badge key={index} variant="destructive" className="gap-1">
                          {item}
                          <button
                            onClick={() =>
                              removePIIContextItem(selectedPIIType, 'forbidden_context', index)
                            }
                            className="ml-1 hover:text-red-200"
                          >
                            <svg xmlns="http://www.w3.org/2000/svg" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>
                          </button>
                        </Badge>
                      )
                    )}
                  </div>
                  <div className="flex gap-2">
                    <Input
                      placeholder="Add forbidden context..."
                      onKeyPress={(e) => {
                        if (e.key === 'Enter') {
                          addPIIContextItem(selectedPIIType, 'forbidden_context', e.currentTarget.value);
                          e.currentTarget.value = '';
                        }
                      }}
                    />
                    <Button
                      onClick={() => {
                        const input = document.querySelector(
                          'input[placeholder="Add forbidden context..."]'
                        ) as HTMLInputElement;
                        if (input) {
                          addPIIContextItem(selectedPIIType, 'forbidden_context', input.value);
                          input.value = '';
                        }
                      }}
                    >
                      <Plus className="h-4 w-4" />
                    </Button>
                  </div>
                </div>

                <div className="space-y-2">
                  <Label>Boost Keywords</Label>
                  <div className="flex flex-wrap gap-2">
                    {value.pii_context_rules[selectedPIIType]?.boost_keywords.map(
                      (item, index) => (
                        <Badge key={index} variant="secondary" className="gap-1">
                          {item}
                          <button
                            onClick={() =>
                              removePIIContextItem(selectedPIIType, 'boost_keywords', index)
                            }
                            className="ml-1 hover:text-gray-200"
                          >
                            <svg xmlns="http://www.w3.org/2000/svg" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>
                          </button>
                        </Badge>
                      )
                    )}
                  </div>
                  <div className="flex gap-2">
                    <Input
                      placeholder="Add boost keyword..."
                      onKeyPress={(e) => {
                        if (e.key === 'Enter') {
                          addPIIContextItem(selectedPIIType, 'boost_keywords', e.currentTarget.value);
                          e.currentTarget.value = '';
                        }
                      }}
                    />
                    <Button
                      onClick={() => {
                        const input = document.querySelector(
                          'input[placeholder="Add boost keyword..."]'
                        ) as HTMLInputElement;
                        if (input) {
                          addPIIContextItem(selectedPIIType, 'boost_keywords', input.value);
                          input.value = '';
                        }
                      }}
                    >
                      <Plus className="h-4 w-4" />
                    </Button>
                  </div>
                </div>
              </div>
            )}
          </CardContent>
        </Card>
      )}
    </div>
  );
}
