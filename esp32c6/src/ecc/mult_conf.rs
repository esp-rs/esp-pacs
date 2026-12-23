#[doc = "Register `MULT_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MULT_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "The key length mode bit of ECC Accelerator. 0: P-192. 1: P-256.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KEY_LENGTH {
    #[doc = "0: P-192 elliptic curve"]
    P192 = 0,
    #[doc = "1: P-256 elliptic curve"]
    P256 = 1,
}
impl From<KEY_LENGTH> for bool {
    #[inline(always)]
    fn from(variant: KEY_LENGTH) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<KEY_LENGTH> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> KEY_LENGTH {
        match self.bits {
            false => KEY_LENGTH::P192,
            true => KEY_LENGTH::P256,
        }
    }
    #[doc = "P-192 elliptic curve"]
    #[inline(always)]
    pub fn is_p192(&self) -> bool {
        *self == KEY_LENGTH::P192
    }
    #[doc = "P-256 elliptic curve"]
    #[inline(always)]
    pub fn is_p256(&self) -> bool {
        *self == KEY_LENGTH::P256
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, KEY_LENGTH>
where
    REG: crate::RegisterSpec,
{
    #[doc = "P-192 elliptic curve"]
    #[inline(always)]
    pub fn p192(self) -> &'a mut REG::W {
        self.variant(KEY_LENGTH::P192)
    }
    #[doc = "P-256 elliptic curve"]
    #[inline(always)]
    pub fn p256(self) -> &'a mut REG::W {
        self.variant(KEY_LENGTH::P256)
    }
}
#[doc = "The work mode bits of ECC Accelerator. 0: Point Mult Mode. 1: Division mode. 2: Point verification mode. 3: Point Verif+mult mode. 4: Jacobian Point Mult Mode. 5: Reserved. 6: Jacobian Point Verification Mode. 7: Point Verif + Jacobian Mult Mode.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum WORK_MODE {
    #[doc = "0: Affine point multiplication mode."]
    PointMul                   = 0,
    #[doc = "2: Affine point verification mode."]
    Verify                     = 2,
    #[doc = "3: Affine point verification followed by point multiplication mode."]
    VerifyThenPointMul         = 3,
    #[doc = "4: Jacobian point multiplication mode."]
    JacobianPointMul           = 4,
    #[doc = "6: Jacobian point verification mode."]
    JacobianVerify             = 6,
    #[doc = "7: Affine point verification followed by Jacobian point multiplication mode."]
    VerifyThenJacobianPointMul = 7,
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
            0 => Some(WORK_MODE::PointMul),
            2 => Some(WORK_MODE::Verify),
            3 => Some(WORK_MODE::VerifyThenPointMul),
            4 => Some(WORK_MODE::JacobianPointMul),
            6 => Some(WORK_MODE::JacobianVerify),
            7 => Some(WORK_MODE::VerifyThenJacobianPointMul),
            _ => None,
        }
    }
    #[doc = "Affine point multiplication mode."]
    #[inline(always)]
    pub fn is_point_mul(&self) -> bool {
        *self == WORK_MODE::PointMul
    }
    #[doc = "Affine point verification mode."]
    #[inline(always)]
    pub fn is_verify(&self) -> bool {
        *self == WORK_MODE::Verify
    }
    #[doc = "Affine point verification followed by point multiplication mode."]
    #[inline(always)]
    pub fn is_verify_then_point_mul(&self) -> bool {
        *self == WORK_MODE::VerifyThenPointMul
    }
    #[doc = "Jacobian point multiplication mode."]
    #[inline(always)]
    pub fn is_jacobian_point_mul(&self) -> bool {
        *self == WORK_MODE::JacobianPointMul
    }
    #[doc = "Jacobian point verification mode."]
    #[inline(always)]
    pub fn is_jacobian_verify(&self) -> bool {
        *self == WORK_MODE::JacobianVerify
    }
    #[doc = "Affine point verification followed by Jacobian point multiplication mode."]
    #[inline(always)]
    pub fn is_verify_then_jacobian_point_mul(&self) -> bool {
        *self == WORK_MODE::VerifyThenJacobianPointMul
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, WORK_MODE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Affine point multiplication mode."]
    #[inline(always)]
    pub fn point_mul(self) -> &'a mut REG::W {
        self.variant(WORK_MODE::PointMul)
    }
    #[doc = "Affine point verification mode."]
    #[inline(always)]
    pub fn verify(self) -> &'a mut REG::W {
        self.variant(WORK_MODE::Verify)
    }
    #[doc = "Affine point verification followed by point multiplication mode."]
    #[inline(always)]
    pub fn verify_then_point_mul(self) -> &'a mut REG::W {
        self.variant(WORK_MODE::VerifyThenPointMul)
    }
    #[doc = "Jacobian point multiplication mode."]
    #[inline(always)]
    pub fn jacobian_point_mul(self) -> &'a mut REG::W {
        self.variant(WORK_MODE::JacobianPointMul)
    }
    #[doc = "Jacobian point verification mode."]
    #[inline(always)]
    pub fn jacobian_verify(self) -> &'a mut REG::W {
        self.variant(WORK_MODE::JacobianVerify)
    }
    #[doc = "Affine point verification followed by Jacobian point multiplication mode."]
    #[inline(always)]
    pub fn verify_then_jacobian_point_mul(self) -> &'a mut REG::W {
        self.variant(WORK_MODE::VerifyThenJacobianPointMul)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Write 1 to start caculation of ECC Accelerator. This bit will be self-cleared after the caculatrion is done."]
    #[inline(always)]
    pub fn start(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 2 - The key length mode bit of ECC Accelerator. 0: P-192. 1: P-256."]
    #[inline(always)]
    pub fn key_length(&self) -> crate::BitReader<KEY_LENGTH> {
        <crate::BitReader<KEY_LENGTH>>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn security_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Write 1 to force on register clock gate."]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:7 - The work mode bits of ECC Accelerator. 0: Point Mult Mode. 1: Division mode. 2: Point verification mode. 3: Point Verif+mult mode. 4: Jacobian Point Mult Mode. 5: Reserved. 6: Jacobian Point Verification Mode. 7: Point Verif + Jacobian Mult Mode."]
    #[inline(always)]
    pub fn work_mode(&self) -> crate::FieldReader<WORK_MODE> {
        <crate::FieldReader<WORK_MODE>>::new(((self.bits >> 5) & 7) as u8)
    }
    #[doc = "Bit 8 - The verification result bit of ECC Accelerator, only valid when calculation is done."]
    #[inline(always)]
    pub fn verification_result(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 31 - ECC memory clock gate force on register"]
    #[inline(always)]
    pub fn mem_clock_gate_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Write 1 to start caculation of ECC Accelerator. This bit will be self-cleared after the caculatrion is done."]
    #[inline(always)]
    pub fn start(&mut self) -> crate::BitWriter<'_, MULT_CONF_SPEC> {
        <crate::BitWriter<'_, MULT_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Write 1 to reset ECC Accelerator."]
    #[inline(always)]
    pub fn reset(&mut self) -> crate::BitWriter<'_, MULT_CONF_SPEC> {
        <crate::BitWriter<'_, MULT_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The key length mode bit of ECC Accelerator. 0: P-192. 1: P-256."]
    #[inline(always)]
    pub fn key_length(&mut self) -> crate::BitWriter<'_, MULT_CONF_SPEC, KEY_LENGTH> {
        <crate::BitWriter<'_, MULT_CONF_SPEC, KEY_LENGTH>>::new(self, 2)
    }
    #[doc = "Bit 3 - Reserved"]
    #[inline(always)]
    pub fn security_mode(&mut self) -> crate::BitWriter<'_, MULT_CONF_SPEC> {
        <crate::BitWriter<'_, MULT_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Write 1 to force on register clock gate."]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, MULT_CONF_SPEC> {
        <crate::BitWriter<'_, MULT_CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 5:7 - The work mode bits of ECC Accelerator. 0: Point Mult Mode. 1: Division mode. 2: Point verification mode. 3: Point Verif+mult mode. 4: Jacobian Point Mult Mode. 5: Reserved. 6: Jacobian Point Verification Mode. 7: Point Verif + Jacobian Mult Mode."]
    #[inline(always)]
    pub fn work_mode(&mut self) -> crate::FieldWriter<'_, MULT_CONF_SPEC, 3, WORK_MODE> {
        <crate::FieldWriter<'_, MULT_CONF_SPEC, 3, WORK_MODE>>::new(self, 5)
    }
    #[doc = "Bit 31 - ECC memory clock gate force on register"]
    #[inline(always)]
    pub fn mem_clock_gate_force_on(&mut self) -> crate::BitWriter<'_, MULT_CONF_SPEC> {
        <crate::BitWriter<'_, MULT_CONF_SPEC>>::new(self, 31)
    }
}
#[doc = "`MULT_CONF` register"]
pub struct MULT_CONF_SPEC;
unsafe impl crate::RegisterSpec for MULT_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x8000_0000;
}
