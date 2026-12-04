//! In-memory device fake shared by unit tests across the crate.

use super::{DeviceError, DeviceOps, Pin, QosSlot, SlotStatus};
use crate::config::turnkey::{QosOperatorPublicKey, YubiKeySerial};
use p256::PublicKey;
use p256_qos::ecdh::diffie_hellman;
use qos_client::yubikey::YubiKeyError;
use qos_p256::P256Pair;
use zeroize::Zeroizing;

/// The PIN the fake accepts — the factory default, matching the hardware
/// tests.
pub(crate) const PIN: &[u8] = qos_client::yubikey::DEFAULT_PIN;

/// Stable serial used by tests that register the fake as a device.
pub(crate) fn serial() -> YubiKeySerial {
    YubiKeySerial::from(0x01c9_5c1f)
}

/// The encryption half of `pair`'s composite public key.
pub(crate) fn encryption_public_key(pair: &P256Pair) -> PublicKey {
    PublicKey::from_sec1_bytes(&pair.public_key().encryption_public_key_bytes())
        .expect("software encryption key is a valid P-256 point")
}

/// In-memory [`DeviceOps`] implementation: per-slot state and a software
/// P-256 pair standing in for the on-device keys.
pub(crate) struct FakeDevice {
    signing: SlotStatus,
    key_agreement: SlotStatus,
    pair: P256Pair,
}

impl FakeDevice {
    pub(crate) fn new(signing: SlotStatus, key_agreement: SlotStatus) -> Self {
        Self {
            signing,
            key_agreement,
            pair: P256Pair::generate().expect("software key generation"),
        }
    }

    /// The composite operator key of the fake's on-device pair.
    pub(crate) fn operator_public_key(&self) -> QosOperatorPublicKey {
        QosOperatorPublicKey::try_from(self.pair.public_key().to_bytes().as_slice())
            .expect("software composite key is well-formed")
    }

    fn slot_status_mut(&mut self, slot: QosSlot) -> &mut SlotStatus {
        match slot {
            QosSlot::Signing => &mut self.signing,
            QosSlot::KeyAgreement => &mut self.key_agreement,
        }
    }

    fn checked_slot(&mut self, pin: &Pin, slot: QosSlot) -> Result<(), DeviceError> {
        match self.slot_status(slot)? {
            SlotStatus::QosProvisioned => {}
            SlotStatus::Empty => return Err(DeviceError::EmptySlot { slot }),
            SlotStatus::KeyWithoutCertificate => {
                return Err(DeviceError::OccupiedWithoutCertificate { slot });
            }
            SlotStatus::UnknownWithoutCertificate { metadata_error } => {
                return Err(DeviceError::UnknownWithoutCertificate {
                    slot,
                    metadata_error,
                });
            }
            SlotStatus::Foreign { subject } => {
                return Err(DeviceError::ForeignSlot { slot, subject });
            }
        }

        if pin.as_bytes() != PIN {
            return Err(DeviceError::WrongPin { tries: 3 });
        }

        Ok(())
    }
}

impl DeviceOps for FakeDevice {
    fn slot_status(&mut self, slot: QosSlot) -> Result<SlotStatus, DeviceError> {
        Ok(self.slot_status_mut(slot).clone())
    }

    fn pair_public_key(&mut self) -> Result<QosOperatorPublicKey, DeviceError> {
        if self.signing == SlotStatus::QosProvisioned
            && self.key_agreement == SlotStatus::QosProvisioned
        {
            Ok(self.operator_public_key())
        } else {
            Err(DeviceError::ReadPairPublicKey {
                error: YubiKeyError::CannotFindSigningKey,
            })
        }
    }

    fn sign(&mut self, pin: &Pin, message: &[u8]) -> Result<Vec<u8>, DeviceError> {
        self.checked_slot(pin, QosSlot::Signing)?;
        Ok(self.pair.sign(message).expect("software P-256 signing"))
    }

    fn key_agreement(
        &mut self,
        pin: &Pin,
        sender_public: PublicKey,
    ) -> Result<Zeroizing<Vec<u8>>, DeviceError> {
        self.checked_slot(pin, QosSlot::KeyAgreement)?;

        let sender_public = p256_qos::PublicKey::from_sec1_bytes(&sender_public.to_sec1_bytes())
            .expect("P-256 public key round-trips through SEC1");
        let secret = diffie_hellman(
            self.pair.encryption_key().to_nonzero_scalar(),
            sender_public.as_affine(),
        );

        Ok(Zeroizing::new(secret.raw_secret_bytes().to_vec()))
    }
}
