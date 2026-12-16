# `tvc`

CLI for [Turnkey Verifiable Cloud](https://turnkey.com) - see [this guide](https://docs.turnkey.com/getting-started/verifiable-cloud-quickstart) for example usage.

## Installation

```bash
cargo install tvc
```

## Authentication

For **local use**, run `tvc login` once and the CLI will read `~/.config/turnkey/` thereafter.

For **programmatic use** (GitHub Actions, etc.), set these three env vars to authenticate without credential files:

| Env | Source |
|---|---|
| `TVC_ORG_ID` | your Turnkey organization UUID |
| `TVC_API_KEY_PUBLIC` | hex-encoded compressed P256 public key |
| `TVC_API_KEY_PRIVATE` | hex-encoded P256 private key |

When all three required vars are present, every command authenticates directly from env. Env vars take precedence over local config files. Setting some but not all is rejected.

The typical flow: run `tvc login` once locally to generate an API key, register the public key in the Turnkey dashboard, then store the values in your CI's secret store (e.g. `TVC_API_KEY_PRIVATE` as a GitHub Secret, the rest as GitHub Variables).

Some commands support environment variables and command-line flags for
programmatic use. Run command help, such as `tvc deploy create --help`, to see
the supported inputs and precedence for that command.

## Usage

### Use a YubiKey Operator

See [Use a YubiKey with `tvc`](YUBIKEY.md) for the setup flow that keeps
management-key operations in `ykman`, including PIV hardening, on-device key
generation, certificate creation, registration, and daily operator use.

### Create an App

```bash
# Login to Turnkey
tvc login

# Generate app config template
tvc app init --name my-app --output my-app.json

# Edit my-app.json to fill in required values (quorumPublicKey, operator keys, etc.)

# Create the app
tvc app create --config-file my-app.json
```

### Create and Approve a Deployment

```bash
# Generate deployment config template
tvc deploy init --output my-deploy.json

# Edit my-deploy.json to fill in required values (appId, container images, etc.)

# Create the deployment
tvc deploy create --config-file my-deploy.json

# To create a deployment without a config file, see:
tvc deploy create --help

# Recommended: uses GetTvcDeployment to fetch manifest and manifest_id automatically
tvc deploy approve \
  --deploy-id <DEPLOYMENT_UUID> \
  --operator-id <OPERATOR_UUID> # Turnkey's ID for your operator (from app create response)

# Alternative: provide manifest file and IDs manually
tvc deploy approve \
  --manifest manifest.json \
  --manifest-id <MANIFEST_UUID> \  # Turnkey's ID for the manifest (from deploy create response)
  --operator-id <OPERATOR_UUID>

# Save a single provisioning bundle JSON for later re-encryption / submission
# flows.
tvc deploy provisioning-details \
  --deploy-id <DEPLOYMENT_UUID> \
  --provision-bundle-out provisioning-bundle.json
```

## Hosted key notes

By default, hosted operator and quorum creation verify request-bound signed output under the
independently pinned Signer quorum key before accepting keys. Supported API
environments are production, preproduction and development. Missing or invalid boot and app
evidence rejects creation output without saving keys. See the
[embedded CLI skill](skills/tvc-deployments/SKILL.md) for usage and recovery guidance.

Hosted creation saves its original request receipt under
`~/.config/turnkey/pending-creations/`. If approval is needed, the command returns
`creation_pending` with a local `operationId` and, when available, an
`activityId`. After approval, run the `verify-result` command printed by the CLI
with the same organization and API environment. Supply the required
`--activity-id`. If the original response was lost, find the activity ID in
Turnkey. The command verifies the result against the saved receipt before
accepting keys. Add `--verbose-proofs` to creation or `verify-result` for the
Signer and AWS checks and the match to the original request. Completed receipts
remain available for later verification.

For testing with unsigned results, pass `--dangerous-skip-verification` to the
creation command. It still submits the creation request to Turnkey. If you lose
a receipt, use `verify-result` with that flag and `--activity-id` to look up
the existing activity. Omit the local operation ID. On completion, both commands
show the public keys from the API as unverified. For a hosted operator, the CLI
leaves the operator out of your local TVC profile. Human output shows
`Proof verification: SKIPPED`, including while the activity is pending.
