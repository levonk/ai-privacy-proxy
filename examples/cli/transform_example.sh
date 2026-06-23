#!/bin/bash
# Example: Transform PII in text input

echo "Example 1: Transform PII with masking"
ai-privacy-proxy transform --input "My email is john@example.com" --mode mask

echo ""
echo "Example 2: Transform PII with hashing"
ai-privacy-proxy transform --input "My SSN is 123-45-6789" --mode hash

echo ""
echo "Example 3: Transform PII with redaction"
ai-privacy-proxy transform --input "My phone is 555-1234" --mode redact

echo ""
echo "Example 4: Transform PII from file"
echo "My email is test@example.com and my SSN is 987-65-4321" > /tmp/input.txt
ai-privacy-proxy transform --file /tmp/input.txt --mode mask

echo ""
echo "Example 5: Transform PII with JSON output"
ai-privacy-proxy transform --input "My name is John Doe" --mode mask --format json
