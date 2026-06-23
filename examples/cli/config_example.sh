#!/bin/bash
# Example: Manage configuration

echo "Example 1: Show current configuration"
ai-privacy-proxy config show

echo ""
echo "Example 2: Validate configuration"
ai-privacy-proxy config validate

echo ""
echo "Example 3: Set configuration value"
ai-privacy-proxy config set detection.confidence_threshold 0.9

echo ""
echo "Example 4: Get configuration value"
ai-privacy-proxy config get detection.confidence_threshold
