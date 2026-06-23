#!/bin/bash
# Example: Analyze PII statistics

echo "Example 1: Analyze PII statistics"
ai-privacy-proxy analyze --input "My email is john@example.com and my phone is 555-1234"

echo ""
echo "Example 2: Analyze PII from file"
echo "My SSN is 123-45-6789 and my email is test@example.com" > /tmp/input.txt
ai-privacy-proxy analyze --file /tmp/input.txt

echo ""
echo "Example 3: Analyze PII with JSON output"
ai-privacy-proxy analyze --input "My name is John Doe, my email is john@example.com, and my phone is 555-1234" --format json

echo ""
echo "Example 4: Analyze PII with TOON format"
ai-privacy-proxy analyze --input "My address is 123 Main St, Anytown, USA" --format toon
