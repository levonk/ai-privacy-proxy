import { useState } from 'react';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Textarea } from '@/components/ui/textarea';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Switch } from '@/components/ui/switch';

interface ExceptionPattern {
  id: string;
  name: string;
  pattern: string;
  pattern_type: 'regex' | 'exact' | 'contains';
  description?: string;
  enabled: boolean;
  applies_to: string[]; // PII types this applies to
}

interface ExceptionPatternEditorProps {
  value: ExceptionPattern[];
  onChange: (value: ExceptionPattern[]) => void;
  piiTypes?: string[];
}

export function ExceptionPatternEditor({
  value,
  onChange,
  piiTypes = [],
}: ExceptionPatternEditorProps) {
  const [newPattern, setNewPattern] = useState<Partial<ExceptionPattern>>({
    name: '',
    pattern: '',
    pattern_type: 'regex',
    enabled: true,
    applies_to: [],
  });

  const addPattern = () => {
    if (!newPattern.name || !newPattern.pattern) return;

    const pattern: ExceptionPattern = {
      id: Date.now().toString(),
      name: newPattern.name,
      pattern: newPattern.pattern,
      pattern_type: newPattern.pattern_type || 'regex',
      description: newPattern.description,
      enabled: newPattern.enabled !== false,
      applies_to: newPattern.applies_to || [],
    };

    onChange([...value, pattern]);
    setNewPattern({
      name: '',
      pattern: '',
      pattern_type: 'regex',
      enabled: true,
      applies_to: [],
    });
  };

  const updatePattern = (id: string, updates: Partial<ExceptionPattern>) => {
    onChange(
      value.map((p) => (p.id === id ? { ...p, ...updates } : p))
    );
  };

  const removePattern = (id: string) => {
    onChange(value.filter((p) => p.id !== id));
  };

  const togglePIIType = (patternId: string, piiType: string) => {
    const pattern = value.find((p) => p.id === patternId);
    if (!pattern) return;

    const appliesTo = pattern.applies_to.includes(piiType)
      ? pattern.applies_to.filter((t) => t !== piiType)
      : [...pattern.applies_to, piiType];

    updatePattern(patternId, { applies_to: appliesTo });
  };

  return (
    <div className="space-y-6">
      {/* Add New Pattern */}
      <Card>
        <CardHeader>
          <CardTitle>Add Exception Pattern</CardTitle>
          <CardDescription>Define patterns that should be excluded from PII detection</CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          <div className="grid grid-cols-2 gap-4">
            <div className="space-y-2">
              <Label htmlFor="pattern-name">Pattern Name</Label>
              <Input
                id="pattern-name"
                value={newPattern.name}
                onChange={(e) => setNewPattern({ ...newPattern, name: e.target.value })}
                placeholder="e.g., Example Emails"
              />
            </div>
            <div className="space-y-2">
              <Label htmlFor="pattern-type">Pattern Type</Label>
              <Select
                value={newPattern.pattern_type}
                onValueChange={(value: 'regex' | 'exact' | 'contains') =>
                  setNewPattern({ ...newPattern, pattern_type: value })
                }
              >
                <SelectTrigger id="pattern-type">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="regex">Regex Pattern</SelectItem>
                  <SelectItem value="exact">Exact Match</SelectItem>
                  <SelectItem value="contains">Contains</SelectItem>
                </SelectContent>
              </Select>
            </div>
          </div>

          <div className="space-y-2">
            <Label htmlFor="pattern-value">Pattern</Label>
            <Textarea
              id="pattern-value"
              value={newPattern.pattern}
              onChange={(e) => setNewPattern({ ...newPattern, pattern: e.target.value })}
              placeholder="e.g., @example\.com$"
              className="font-mono"
            />
          </div>

          <div className="space-y-2">
            <Label htmlFor="pattern-description">Description (optional)</Label>
            <Input
              id="pattern-description"
              value={newPattern.description}
              onChange={(e) => setNewPattern({ ...newPattern, description: e.target.value })}
              placeholder="Describe when this exception applies"
            />
          </div>

          {piiTypes.length > 0 && (
            <div className="space-y-2">
              <Label>Applies to PII Types</Label>
              <div className="flex flex-wrap gap-2">
                {piiTypes.map((type) => (
                  <Badge
                    key={type}
                    variant={newPattern.applies_to?.includes(type) ? 'default' : 'outline'}
                    className="cursor-pointer"
                    onClick={() => {
                      const appliesTo = newPattern.applies_to?.includes(type)
                        ? newPattern.applies_to.filter((t) => t !== type)
                        : [...(newPattern.applies_to || []), type];
                      setNewPattern({ ...newPattern, applies_to });
                    }}
                  >
                    {type}
                  </Badge>
                ))}
              </div>
            </div>
          )}

          <div className="flex items-center space-x-2">
            <Switch
              id="pattern-enabled"
              checked={newPattern.enabled !== false}
              onCheckedChange={(checked) => setNewPattern({ ...newPattern, enabled: checked })}
            />
            <Label htmlFor="pattern-enabled">Enable this pattern</Label>
          </div>

          <Button onClick={addPattern} className="w-full">
            Add Pattern
          </Button>
        </CardContent>
      </Card>

      {/* Existing Patterns */}
      <div className="space-y-4">
        <h3 className="text-lg font-semibold">Existing Exception Patterns</h3>
        {value.length === 0 ? (
          <p className="text-sm text-muted-foreground">No exception patterns defined yet.</p>
        ) : (
          value.map((pattern) => (
            <Card key={pattern.id}>
              <CardHeader>
                <div className="flex items-start justify-between">
                  <div className="space-y-1">
                    <CardTitle className="text-lg">{pattern.name}</CardTitle>
                    {pattern.description && (
                      <CardDescription>{pattern.description}</CardDescription>
                    )}
                  </div>
                  <div className="flex items-center gap-2">
                    <Switch
                      checked={pattern.enabled}
                      onCheckedChange={(checked) => updatePattern(pattern.id, { enabled: checked })}
                    />
                    <Button
                      variant="destructive"
                      size="sm"
                      onClick={() => removePattern(pattern.id)}
                    >
                      Remove
                    </Button>
                  </div>
                </div>
              </CardHeader>
              <CardContent className="space-y-4">
                <div className="space-y-2">
                  <Label>Pattern</Label>
                  <code className="block bg-muted p-2 rounded text-sm font-mono">
                    {pattern.pattern}
                  </code>
                </div>

                <div className="flex items-center gap-4">
                  <div className="space-y-1">
                    <Label className="text-xs">Type</Label>
                    <Badge variant="outline">{pattern.pattern_type}</Badge>
                  </div>
                  {pattern.applies_to.length > 0 && (
                    <div className="space-y-1">
                      <Label className="text-xs">Applies to</Label>
                      <div className="flex flex-wrap gap-1">
                        {pattern.applies_to.map((type) => (
                          <Badge key={type} variant="secondary" className="text-xs">
                            {type}
                          </Badge>
                        ))}
                      </div>
                    </div>
                  )}
                </div>

                {piiTypes.length > 0 && (
                  <div className="space-y-2 pt-4 border-t">
                    <Label className="text-xs">Modify PII Type Scope</Label>
                    <div className="flex flex-wrap gap-2">
                      {piiTypes.map((type) => (
                        <Badge
                          key={type}
                          variant={pattern.applies_to.includes(type) ? 'default' : 'outline'}
                          className="cursor-pointer text-xs"
                          onClick={() => togglePIIType(pattern.id, type)}
                        >
                          {type}
                        </Badge>
                      ))}
                    </div>
                  </div>
                )}
              </CardContent>
            </Card>
          ))
        )}
      </div>
    </div>
  );
}
