#[doc = "Register `CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "The work mode bits of ECDSA Accelerator. 0: Signature Verify Mode. 1: Signature Generate Mode. 2: Export Public Key Mode. 3: invalid.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum WORK_MODE {
    #[doc = "0: Signature verification mode."]
    SignVerify   = 0,
    #[doc = "1: Signature generation mode."]
    SignGen      = 1,
    #[doc = "2: Public key export mode."]
    ExportPubkey = 2,
}
impl From<WORK_MODE> for u8 {
    #[inline(always)]
    fn from(variant: WORK_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for WORK_MODE {
    type Ux = u8;
}
impl crate::IsEnum for WORK_MODE {}
impl crate::FieldReader<WORK_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<WORK_MODE> {
        match self.bits {
            0 => Some(WORK_MODE::SignVerify),
            1 => Some(WORK_MODE::SignGen),
            2 => Some(WORK_MODE::ExportPubkey),
            _ => None,
        }
    }
    #[doc = "Signature verification mode."]
    #[inline(always)]
    pub fn is_sign_verify(&self) -> bool {
        *self == WORK_MODE::SignVerify
    }
    #[doc = "Signature generation mode."]
    #[inline(always)]
    pub fn is_sign_gen(&self) -> bool {
        *self == WORK_MODE::SignGen
    }
    #[doc = "Public key export mode."]
    #[inline(always)]
    pub fn is_export_pubkey(&self) -> bool {
        *self == WORK_MODE::ExportPubkey
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, WORK_MODE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Signature verification mode."]
    #[inline(always)]
    pub fn sign_verify(self) -> &'a mut REG::W {
        self.variant(WORK_MODE::SignVerify)
    }
    #[doc = "Signature generation mode."]
    #[inline(always)]
    pub fn sign_gen(self) -> &'a mut REG::W {
        self.variant(WORK_MODE::SignGen)
    }
    #[doc = "Public key export mode."]
    #[inline(always)]
    pub fn export_pubkey(self) -> &'a mut REG::W {
        self.variant(WORK_MODE::ExportPubkey)
    }
}
#[doc = "The ecc curve select bit of ECDSA Accelerator. 0: P-192. 1: P-256. 2: P-384 3: SM2.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ECC_CURVE {
    #[doc = "0: NIST P-192 elliptic curve."]
    P192 = 0,
    #[doc = "1: NIST P-256 elliptic curve."]
    P256 = 1,
    #[doc = "2: NIST P-384 elliptic curve."]
    P384 = 2,
    #[doc = "3: SM2 elliptic curve."]
    Sm2  = 3,
}
impl From<ECC_CURVE> for u8 {
    #[inline(always)]
    fn from(variant: ECC_CURVE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for ECC_CURVE {
    type Ux = u8;
}
impl crate::IsEnum for ECC_CURVE {}
impl crate::FieldReader<ECC_CURVE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> ECC_CURVE {
        match self.bits {
            0 => ECC_CURVE::P192,
            1 => ECC_CURVE::P256,
            2 => ECC_CURVE::P384,
            3 => ECC_CURVE::Sm2,
            _ => unreachable!(),
        }
    }
    #[doc = "NIST P-192 elliptic curve."]
    #[inline(always)]
    pub fn is_p192(&self) -> bool {
        *self == ECC_CURVE::P192
    }
    #[doc = "NIST P-256 elliptic curve."]
    #[inline(always)]
    pub fn is_p256(&self) -> bool {
        *self == ECC_CURVE::P256
    }
    #[doc = "NIST P-384 elliptic curve."]
    #[inline(always)]
    pub fn is_p384(&self) -> bool {
        *self == ECC_CURVE::P384
    }
    #[doc = "SM2 elliptic curve."]
    #[inline(always)]
    pub fn is_sm2(&self) -> bool {
        *self == ECC_CURVE::Sm2
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, ECC_CURVE, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "NIST P-192 elliptic curve."]
    #[inline(always)]
    pub fn p192(self) -> &'a mut REG::W {
        self.variant(ECC_CURVE::P192)
    }
    #[doc = "NIST P-256 elliptic curve."]
    #[inline(always)]
    pub fn p256(self) -> &'a mut REG::W {
        self.variant(ECC_CURVE::P256)
    }
    #[doc = "NIST P-384 elliptic curve."]
    #[inline(always)]
    pub fn p384(self) -> &'a mut REG::W {
        self.variant(ECC_CURVE::P384)
    }
    #[doc = "SM2 elliptic curve."]
    #[inline(always)]
    pub fn sm2(self) -> &'a mut REG::W {
        self.variant(ECC_CURVE::Sm2)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - The work mode bits of ECDSA Accelerator. 0: Signature Verify Mode. 1: Signature Generate Mode. 2: Export Public Key Mode. 3: invalid."]
    #[inline(always)]
    pub fn work_mode(&self) -> crate::FieldReader<WORK_MODE> {
        <crate::FieldReader<WORK_MODE>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - The ecc curve select bit of ECDSA Accelerator. 0: P-192. 1: P-256. 2: P-384 3: SM2."]
    #[inline(always)]
    pub fn ecc_curve(&self) -> crate::FieldReader<ECC_CURVE> {
        <crate::FieldReader<ECC_CURVE>>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4 - The source of k select bit. 0: k is automatically generated by hardware. 1: k is written by software."]
    #[inline(always)]
    pub fn software_set_k(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - The source of z select bit. 0: z is generated from SHA result. 1: z is written by software."]
    #[inline(always)]
    pub fn software_set_z(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - The source of hardware generated k. 0: k is generated by TRNG. 1: k is generated by deterministic derivation algorithm."]
    #[inline(always)]
    pub fn deterministic_k(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Configures the ECDSA use software key or hardware key.\\\\ 0: Software key. \\\\ 1: Hardware key. \\\\"]
    #[inline(always)]
    pub fn use_hardware_key(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - The work mode bits of ECDSA Accelerator. 0: Signature Verify Mode. 1: Signature Generate Mode. 2: Export Public Key Mode. 3: invalid."]
    #[inline(always)]
    pub fn work_mode(&mut self) -> crate::FieldWriter<'_, CONF_SPEC, 2, WORK_MODE> {
        <crate::FieldWriter<'_, CONF_SPEC, 2, WORK_MODE>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - The ecc curve select bit of ECDSA Accelerator. 0: P-192. 1: P-256. 2: P-384 3: SM2."]
    #[inline(always)]
    pub fn ecc_curve(&mut self) -> crate::FieldWriter<'_, CONF_SPEC, 2, ECC_CURVE, crate::Safe> {
        <crate::FieldWriter<'_, CONF_SPEC, 2, ECC_CURVE, crate::Safe>>::new(self, 2)
    }
    #[doc = "Bit 4 - The source of k select bit. 0: k is automatically generated by hardware. 1: k is written by software."]
    #[inline(always)]
    pub fn software_set_k(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - The source of z select bit. 0: z is generated from SHA result. 1: z is written by software."]
    #[inline(always)]
    pub fn software_set_z(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - The source of hardware generated k. 0: k is generated by TRNG. 1: k is generated by deterministic derivation algorithm."]
    #[inline(always)]
    pub fn deterministic_k(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures the ECDSA use software key or hardware key.\\\\ 0: Software key. \\\\ 1: Hardware key. \\\\"]
    #[inline(always)]
    pub fn use_hardware_key(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 7)
    }
}
#[doc = "`CONF` register"]
pub struct CONF_SPEC;
unsafe impl crate::RegisterSpec for CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
