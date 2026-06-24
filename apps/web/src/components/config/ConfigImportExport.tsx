import { useState } from 'react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { Label } from '@/components/ui/label';
import { Textarea } from '@/components/ui/textarea';
import { exportConfigurationYAML, importConfigurationYAML } from '@/lib/config-api';

interface ConfigImportExportProps {
  config: any;
  onImport: (config: any) => void;
}

export function ConfigImportExport({ config, onImport }: ConfigImportExportProps) {
  const [exportFormat, setExportFormat] = useState<'json' | 'yaml'>('json');
  const [importData, setImportData] = useState('');
  const [importError, setImportError] = useState<string | null>(null);
  const [isExporting, setIsExporting] = useState(false);
  const [isImporting, setIsImporting] = useState(false);

  const handleExportJSON = () => {
    const json = JSON.stringify(config, null, 2);
    const blob = new Blob([json], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = url;
    link.download = 'privacy-config.json';
    link.click();
    URL.revokeObjectURL(url);
  };

  const handleExportYAML = async () => {
    setIsExporting(true);
    try {
      const result = await exportConfigurationYAML(config);
      if (result.success && result.data?.yaml) {
        const blob = new Blob([result.data.yaml], { type: 'text/yaml' });
        const url = URL.createObjectURL(blob);
        const link = document.createElement('a');
        link.href = url;
        link.download = 'privacy-config.yaml';
        link.click();
        URL.revokeObjectURL(url);
      } else {
        setImportError(result.error?.message || 'Failed to export YAML');
      }
    } catch (error) {
      setImportError(error instanceof Error ? error.message : 'Export failed');
    } finally {
      setIsExporting(false);
    }
  };

  const handleExport = () => {
    if (exportFormat === 'json') {
      handleExportJSON();
    } else {
      handleExportYAML();
    }
  };

  const handleImportJSON = (event: React.ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0];
    if (!file) return;

    const reader = new FileReader();
    reader.onload = (e) => {
      try {
        const imported = JSON.parse(e.target?.result as string);
        onImport(imported);
        setImportError(null);
      } catch (error) {
        setImportError('Invalid JSON file');
      }
    };
    reader.readAsText(file);
  };

  const handleImportYAML = async () => {
    if (!importData.trim()) {
      setImportError('Please enter YAML configuration');
      return;
    }

    setIsImporting(true);
    try {
      const result = await importConfigurationYAML(importData);
      if (result.success && result.data) {
        onImport(result.data);
        setImportData('');
        setImportError(null);
      } else {
        setImportError(result.error?.message || 'Failed to import YAML');
      }
    } catch (error) {
      setImportError(error instanceof Error ? error.message : 'Import failed');
    } finally {
      setIsImporting(false);
    }
  };

  const exportPreview = exportFormat === 'json' 
    ? JSON.stringify(config, null, 2)
    : 'Click "Export" to generate YAML (requires backend connection)';

  return (
    <Card>
      <CardHeader>
        <CardTitle>Import / Export Configuration</CardTitle>
        <CardDescription>Share your configuration by exporting or load from file</CardDescription>
      </CardHeader>
      <CardContent>
        <Tabs defaultValue="export" className="w-full">
          <TabsList className="grid w-full grid-cols-2">
            <TabsTrigger value="export">Export</TabsTrigger>
            <TabsTrigger value="import">Import</TabsTrigger>
          </TabsList>

          <TabsContent value="export" className="space-y-4">
            <div className="space-y-2">
              <Label>Export Format</Label>
              <div className="flex gap-2">
                <Button
                  variant={exportFormat === 'json' ? 'default' : 'outline'}
                  onClick={() => setExportFormat('json')}
                >
                  JSON
                </Button>
                <Button
                  variant={exportFormat === 'yaml' ? 'default' : 'outline'}
                  onClick={() => setExportFormat('yaml')}
                >
                  YAML
                </Button>
              </div>
            </div>

            <div className="space-y-2">
              <Label>Preview</Label>
              <Textarea
                value={exportPreview}
                readOnly
                className="font-mono text-sm min-h-[200px]"
              />
            </div>

            <Button onClick={handleExport} disabled={isExporting} className="w-full">
              {isExporting ? 'Exporting...' : `Export as ${exportFormat.toUpperCase()}`}
            </Button>
          </TabsContent>

          <TabsContent value="import" className="space-y-4">
            <Tabs defaultValue="file" className="w-full">
              <TabsList className="grid w-full grid-cols-2">
                <TabsTrigger value="file">Import from File</TabsTrigger>
                <TabsTrigger value="yaml">Import YAML</TabsTrigger>
              </TabsList>

              <TabsContent value="file" className="space-y-4">
                <div className="space-y-2">
                  <Label htmlFor="import-file">Import JSON Configuration</Label>
                  <input
                    id="import-file"
                    type="file"
                    accept=".json"
                    onChange={handleImportJSON}
                    className="block w-full text-sm text-gray-500
                      file:mr-4 file:py-2 file:px-4
                      file:rounded-md file:border-0
                      file:text-sm file:font-semibold
                      file:bg-primary file:text-primary-foreground
                      hover:file:bg-primary/80"
                  />
                </div>
              </TabsContent>

              <TabsContent value="yaml" className="space-y-4">
                <div className="space-y-2">
                  <Label htmlFor="import-yaml">YAML Configuration</Label>
                  <Textarea
                    id="import-yaml"
                    value={importData}
                    onChange={(e) => setImportData(e.target.value)}
                    placeholder="Paste YAML configuration here..."
                    className="font-mono text-sm min-h-[200px]"
                  />
                </div>

                <Button
                  onClick={handleImportYAML}
                  disabled={isImporting || !importData.trim()}
                  className="w-full"
                >
                  {isImporting ? 'Importing...' : 'Import YAML'}
                </Button>
              </TabsContent>
            </Tabs>

            {importError && (
              <div className="p-3 bg-destructive/10 border border-destructive/20 rounded-md">
                <p className="text-sm text-destructive">{importError}</p>
              </div>
            )}
          </TabsContent>
        </Tabs>
      </CardContent>
    </Card>
  );
}
