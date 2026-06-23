#!/bin/bash
# Example: Detect PII in text input

echo "Example 1: Detect PII in text input"
ai-privacy-proxy detect --input "My email is john@example.com and my phone is 555-1234"

echo ""
echo "Example 2: Detect PII from file"
echo "My SSN is 123-45-6789" > /tmp/input.txt
ai-privacy-proxy detect --file /tmp/input.txt

echo ""
echo "Example 3: Detect PII with JSON output"
ai-privacy-proxy detect --input "My name is John Doe and my email is john@example.com" --format json

echo ""
echo "Example 4: Detect PII with TOON format"
ai-privacy-proxy detect --input "My address is 123 Main St, Anytown, USA" --format toon
