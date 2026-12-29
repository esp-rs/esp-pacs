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
#[doc = "The ecc curve select bit of ECDSA Accelerator. 0: P-192. 1: P-256.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ECC_CURVE {
    #[doc = "0: NIST P-192 elliptic curve."]
    P192 = 0,
    #[doc = "1: NIST P-256 elliptic curve."]
    P256 = 1,
}
impl From<ECC_CURVE> for bool {
    #[inline(always)]
    fn from(variant: ECC_CURVE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<ECC_CURVE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> ECC_CURVE {
        match self.bits {
            false => ECC_CURVE::P192,
            true => ECC_CURVE::P256,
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
}
impl<'a, REG> crate::BitWriter<'a, REG, ECC_CURVE>
where
    REG: crate::RegisterSpec,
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
}
#[doc = "The source of z select bit. 0: z is generated from SHA result. 1: z is written by software.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SOFTWARE_SET_Z {
    #[doc = "0: Parameter z is generated from SHA peripheral result."]
    ShaPeri  = 0,
    #[doc = "1: Parameter z is written by software."]
    Software = 1,
}
impl From<SOFTWARE_SET_Z> for bool {
    #[inline(always)]
    fn from(variant: SOFTWARE_SET_Z) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<SOFTWARE_SET_Z> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SOFTWARE_SET_Z {
        match self.bits {
            false => SOFTWARE_SET_Z::ShaPeri,
            true => SOFTWARE_SET_Z::Software,
        }
    }
    #[doc = "Parameter z is generated from SHA peripheral result."]
    #[inline(always)]
    pub fn is_sha_peri(&self) -> bool {
        *self == SOFTWARE_SET_Z::ShaPeri
    }
    #[doc = "Parameter z is written by software."]
    #[inline(always)]
    pub fn is_software(&self) -> bool {
        *self == SOFTWARE_SET_Z::Software
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, SOFTWARE_SET_Z>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Parameter z is generated from SHA peripheral result."]
    #[inline(always)]
    pub fn sha_peri(self) -> &'a mut REG::W {
        self.variant(SOFTWARE_SET_Z::ShaPeri)
    }
    #[doc = "Parameter z is written by software."]
    #[inline(always)]
    pub fn software(self) -> &'a mut REG::W {
        self.variant(SOFTWARE_SET_Z::Software)
    }
}
#[doc = "The source of hardware generated k. 0: k is generated by TRNG. 1: k is generated by deterministic derivation algorithm.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DETERMINISTIC_K {
    #[doc = "0: Parameter k is generated by TRNG."]
    Trng          = 0,
    #[doc = "1: Parameter k is generated by deterministic derivation algorithm."]
    Deterministic = 1,
}
impl From<DETERMINISTIC_K> for bool {
    #[inline(always)]
    fn from(variant: DETERMINISTIC_K) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<DETERMINISTIC_K> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DETERMINISTIC_K {
        match self.bits {
            false => DETERMINISTIC_K::Trng,
            true => DETERMINISTIC_K::Deterministic,
        }
    }
    #[doc = "Parameter k is generated by TRNG."]
    #[inline(always)]
    pub fn is_trng(&self) -> bool {
        *self == DETERMINISTIC_K::Trng
    }
    #[doc = "Parameter k is generated by deterministic derivation algorithm."]
    #[inline(always)]
    pub fn is_deterministic(&self) -> bool {
        *self == DETERMINISTIC_K::Deterministic
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, DETERMINISTIC_K>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Parameter k is generated by TRNG."]
    #[inline(always)]
    pub fn trng(self) -> &'a mut REG::W {
        self.variant(DETERMINISTIC_K::Trng)
    }
    #[doc = "Parameter k is generated by deterministic derivation algorithm."]
    #[inline(always)]
    pub fn deterministic(self) -> &'a mut REG::W {
        self.variant(DETERMINISTIC_K::Deterministic)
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
    #[doc = "Bit 2 - The ecc curve select bit of ECDSA Accelerator. 0: P-192. 1: P-256."]
    #[inline(always)]
    pub fn ecc_curve(&self) -> crate::BitReader<ECC_CURVE> {
        <crate::BitReader<ECC_CURVE>>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - The source of k select bit. 0: k is automatically generated by hardware. 1: k is written by software."]
    #[inline(always)]
    pub fn software_set_k(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The source of z select bit. 0: z is generated from SHA result. 1: z is written by software."]
    #[inline(always)]
    pub fn software_set_z(&self) -> crate::BitReader<SOFTWARE_SET_Z> {
        <crate::BitReader<SOFTWARE_SET_Z>>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - The source of hardware generated k. 0: k is generated by TRNG. 1: k is generated by deterministic derivation algorithm."]
    #[inline(always)]
    pub fn deterministic_k(&self) -> crate::BitReader<DETERMINISTIC_K> {
        <crate::BitReader<DETERMINISTIC_K>>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:21 - The (loop number - 1) value in the deterministic derivation algorithm to derive k."]
    #[inline(always)]
    pub fn deterministic_loop(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 6) & 0xffff) as u16)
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
    #[doc = "Bit 2 - The ecc curve select bit of ECDSA Accelerator. 0: P-192. 1: P-256."]
    #[inline(always)]
    pub fn ecc_curve(&mut self) -> crate::BitWriter<'_, CONF_SPEC, ECC_CURVE> {
        <crate::BitWriter<'_, CONF_SPEC, ECC_CURVE>>::new(self, 2)
    }
    #[doc = "Bit 3 - The source of k select bit. 0: k is automatically generated by hardware. 1: k is written by software."]
    #[inline(always)]
    pub fn software_set_k(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - The source of z select bit. 0: z is generated from SHA result. 1: z is written by software."]
    #[inline(always)]
    pub fn software_set_z(&mut self) -> crate::BitWriter<'_, CONF_SPEC, SOFTWARE_SET_Z> {
        <crate::BitWriter<'_, CONF_SPEC, SOFTWARE_SET_Z>>::new(self, 4)
    }
    #[doc = "Bit 5 - The source of hardware generated k. 0: k is generated by TRNG. 1: k is generated by deterministic derivation algorithm."]
    #[inline(always)]
    pub fn deterministic_k(&mut self) -> crate::BitWriter<'_, CONF_SPEC, DETERMINISTIC_K> {
        <crate::BitWriter<'_, CONF_SPEC, DETERMINISTIC_K>>::new(self, 5)
    }
    #[doc = "Bits 6:21 - The (loop number - 1) value in the deterministic derivation algorithm to derive k."]
    #[inline(always)]
    pub fn deterministic_loop(&mut self) -> crate::FieldWriter<'_, CONF_SPEC, 16, u16> {
        <crate::FieldWriter<'_, CONF_SPEC, 16, u16>>::new(self, 6)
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
