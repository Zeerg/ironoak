# HashiCorp Configuration Language (HCL 2.0) representative corpus
// Line comments and /* block comments */ are both supported.
/* Multi-line
   block comment */

terraform {
  required_version = ">= 1.8.0"

  required_providers {
    aws = {
      source  = "hashicorp/aws"
      version = "~> 5.0"
    }
  }
}

variable "environment" {
  type        = string
  default     = "prod"
  description = "Target deployment environment"

  validation {
    condition     = contains(["dev", "staging", "prod"], var.environment)
    error_message = "Must be dev, staging, or prod."
  }
}

variable "cidrs" {
  type    = list(string)
  default = ["10.0.1.0/24", "10.0.2.0/24",]
}

locals {
  is_prod   = var.environment == "prod"
  replicas  = local.is_prod ? 3 : 1
  base-name = "ironoak-${var.environment}"
  escaped   = "literal $${not_interp} and %%{not_dir} \n\t\"\\"
  math_expr = -(1 + 2) * 3 / 4 % 5 + 1.5e2
  logic     = !false && (true || null == null) && 1 < 2 && 2 <= 2 && 3 > 2 && 3 >= 3

  # Object with bare, quoted, parenthesized, and colon-assigned keys
  tags = {
    Name        = local.base-name
    "env:stage" : var.environment
    (local.base-name) = "active",
    for         = "keyword-key"
    in          = "keyword-key-2"
  }

  # Tuple and object comprehensions with grouping ellipsis and conditions
  upper_cidrs = [for idx, cidr in var.cidrs : upper(cidr) if idx >= 0]
  grouped_map = {
    for idx, cidr in var.cidrs :
    cidr => idx...
    if cidr != ""
  }

  # Splat expressions, legacy numeric indexing, and function expansion
  first_subnet = aws_subnet.private.0.id
  all_ids      = aws_subnet.private[*].id
  legacy_ids   = aws_subnet.private.*.id
  merged       = merge(local.tags, { managed = true })
  first_nonemp = coalesce(var.cidrs...)
  parsed_arn   = provider::aws::arn_parse("arn:aws:s3:::example-bucket")

  # Template directives inside quoted strings
  banner = "env=%{~ if local.is_prod ~}PRODUCTION%{~ else ~}NON-PROD%{~ endif ~}"
  csv    = "%{ for i, c in var.cidrs }${i}:${c},%{ endfor }"

  # Standard and indented heredocs with interpolation and directives
  policy_json = <<-EOF
    {
      "Version": "2012-10-17",
      "Statement": [
        %{ for cidr in var.cidrs ~}
        { "Effect": "Allow", "Resource": "${cidr}" }
        %{ endfor ~}
      ]
    }
  EOF

  raw_script = <<SCRIPT
#!/bin/sh
echo "deploying ${local.base-name}"
SCRIPT

  inline_decoded = jsondecode(<<JSON
{"enabled": true, "count": 4}
JSON
  )
}

resource "aws_vpc" "main" {
  cidr_block           = "10.0.0.0/16"
  enable_dns_hostnames = true
  tags                 = local.tags
}

resource "aws_security_group" "app" {
  name   = "${local.base-name}-sg"
  vpc_id = aws_vpc.main.id

  dynamic "ingress" {
    for_each = [80, 443]
    content {
      from_port   = ingress.value
      to_port     = ingress.value
      protocol    = "tcp"
      cidr_blocks = var.cidrs
    }
  }

  egress { from_port = 0 }
}

output "vpc_id" {
  value = aws_vpc.main.id
}
