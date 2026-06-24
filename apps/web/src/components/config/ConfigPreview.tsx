import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';

interface ConfigPreviewProps {
  config: any;
  onCopy?: () => void;
}

export function ConfigPreview({ config, onCopy }: ConfigPreviewProps) {
  const handleCopy = () => {
    const json = JSON.stringify(config, null, 2);
    navigator.clipboard.writeText(json);
    if (onCopy) onCopy();
  };

  const formatConfig = (data: any, indent = 0): string => {
    if (data === null) return 'null';
    if (data === undefined) return 'undefined';
    if (typeof data === 'string') return `"${data}"`;
    if (typeof data === 'number') return data.toString();
    if (typeof data === 'boolean') return data.toString();
    if (Array.isArray(data)) {
      const items = data.map((item) => formatConfig(item, indent + 2));
      return `[\n${' '.repeat(indent + 2)}${items.join(',\n' + ' '.repeat(indent + 2))}\n${' '.repeat(indent)}]`;
    }
    if (typeof data === 'object') {
      const entries = Object.entries(data).map(([key, value]) => {
        return `${' '.repeat(indent + 2)}"${key}": ${formatConfig(value, indent + 2)}`;
      });
      return `{\n${entries.join(',\n')}\n${' '.repeat(indent)}}`;
    }
    return String(data);
  };

  const getConfigStats = () => {
    const stats = {
      piiTypes: 0,
      enabledTypes: 0,
      transformationModes: new Set<string>(),
      totalPatterns: 0,
    };

    if (config.piiConfigs) {
      stats.piiTypes = config.piiConfigs.length;
      stats.enabledTypes = config.piiConfigs.filter((c: any) => c.enabled).length;
      config.piiConfigs.forEach((c: any) => {
        if (c.transformation?.mode) {
          stats.transformationModes.add(c.transformation.mode);
        }
      });
    }

    if (config.exceptionPatterns) {
      stats.totalPatterns = config.exceptionPatterns.length;
    }

    return stats;
  };

  const stats = getConfigStats();

  return (
    <Card>
      <CardHeader>
        <div className="flex items-center justify-between">
          <div>
            <CardTitle>Configuration Preview</CardTitle>
            <CardDescription>JSON representation of the current configuration</CardDescription>
          </div>
          <Button variant="outline" size="sm" onClick={handleCopy}>
            Copy JSON
          </Button>
        </div>
      </CardHeader>
      <CardContent>
        <Tabs defaultValue="json" className="w-full">
          <TabsList className="grid w-full grid-cols-2">
            <TabsTrigger value="json">JSON</TabsTrigger>
            <TabsTrigger value="stats">Statistics</TabsTrigger>
          </TabsList>

          <TabsContent value="json" className="mt-4">
            <pre className="bg-gray-900 text-gray-100 p-4 rounded-lg overflow-x-auto text-sm">
              {JSON.stringify(config, null, 2)}
            </pre>
          </TabsContent>

          <TabsContent value="stats" className="mt-4 space-y-4">
            <div className="grid grid-cols-2 gap-4">
              <div className="space-y-2">
                <h4 className="font-semibold text-sm">PII Types</h4>
                <div className="flex items-center gap-2">
                  <Badge variant="secondary">{stats.piiTypes} total</Badge>
                  <Badge variant="default">{stats.enabledTypes} enabled</Badge>
                </div>
              </div>

              <div className="space-y-2">
                <h4 className="font-semibold text-sm">Transformation Modes</h4>
                <div className="flex flex-wrap gap-1">
                  {Array.from(stats.transformationModes).map((mode) => (
                    <Badge key={mode} variant="outline" className="text-xs">
                      {mode}
                    </Badge>
                  ))}
                </div>
              </div>

              <div className="space-y-2">
                <h4 className="font-semibold text-sm">Exception Patterns</h4>
                <Badge variant="secondary">{stats.totalPatterns} patterns</Badge>
              </div>

              {config.contextRules && (
                <div className="space-y-2">
                  <h4 className="font-semibold text-sm">Context Rules</h4>
                  <Badge variant={config.contextRules.enabled ? 'default' : 'secondary'}>
                    {config.contextRules.enabled ? 'Enabled' : 'Disabled'}
                  </Badge>
                </div>
              )}
            </div>

            {config.contextRules?.enabled && (
              <div className="pt-4 border-t space-y-2">
                <h4 className="font-semibold text-sm">Context Details</h4>
                <div className="grid grid-cols-2 gap-2 text-sm">
                  <div>
                    <span className="text-muted-foreground">Window Size:</span>{' '}
                    {config.contextRules.context_window} chars
                  </div>
                  <div>
                    <span className="text-muted-foreground">Sensitive Keywords:</span>{' '}
                    {config.contextRules.sensitive_keywords?.length || 0}
                  </div>
                  <div>
                    <span className="text-muted-foreground">Safe Keywords:</span>{' '}
                    {config.contextRules.safe_keywords?.length || 0}
                  </div>
                  <div>
                    <span className="text-muted-foreground">PII Context Rules:</span>{' '}
                    {Object.keys(config.contextRules.pii_context_rules || {}).length}
                  </div>
                </div>
              </div>
            )}
          </TabsContent>
        </Tabs>
      </CardContent>
    </Card>
  );
}
