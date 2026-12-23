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
#[doc = "Configures the key length mode bit of ECC Accelerator. \\\\ 0: P-192\\\\ 1: P-256\\\\ 2: P-384\\\\ 3: SM2.\\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum KEY_LENGTH {
    #[doc = "0: P-192 elliptic curve"]
    P192 = 0,
    #[doc = "1: P-256 elliptic curve"]
    P256 = 1,
    #[doc = "2: P-384 elliptic curve"]
    P384 = 2,
    #[doc = "3: SM2 elliptic curve"]
    Sm2  = 3,
}
impl From<KEY_LENGTH> for u8 {
    #[inline(always)]
    fn from(variant: KEY_LENGTH) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for KEY_LENGTH {
    type Ux = u8;
}
impl crate::IsEnum for KEY_LENGTH {}
impl crate::FieldReader<KEY_LENGTH> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> KEY_LENGTH {
        match self.bits {
            0 => KEY_LENGTH::P192,
            1 => KEY_LENGTH::P256,
            2 => KEY_LENGTH::P384,
            3 => KEY_LENGTH::Sm2,
            _ => unreachable!(),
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
    #[doc = "P-384 elliptic curve"]
    #[inline(always)]
    pub fn is_p384(&self) -> bool {
        *self == KEY_LENGTH::P384
    }
    #[doc = "SM2 elliptic curve"]
    #[inline(always)]
    pub fn is_sm2(&self) -> bool {
        *self == KEY_LENGTH::Sm2
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, KEY_LENGTH, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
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
    #[doc = "P-384 elliptic curve"]
    #[inline(always)]
    pub fn p384(self) -> &'a mut REG::W {
        self.variant(KEY_LENGTH::P384)
    }
    #[doc = "SM2 elliptic curve"]
    #[inline(always)]
    pub fn sm2(self) -> &'a mut REG::W {
        self.variant(KEY_LENGTH::Sm2)
    }
}
#[doc = "Configures the mod base of mod operation, only valid in work_mode 8-11. \\\\ 0: n(order of curve)\\\\ 1: p(mod base of curve)\\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MOD_BASE {
    #[doc = "0: Use curve order n as modulus."]
    OrderN = 0,
    #[doc = "1: Use field prime p as modulus."]
    PrimeP = 1,
}
impl From<MOD_BASE> for bool {
    #[inline(always)]
    fn from(variant: MOD_BASE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<MOD_BASE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> MOD_BASE {
        match self.bits {
            false => MOD_BASE::OrderN,
            true => MOD_BASE::PrimeP,
        }
    }
    #[doc = "Use curve order n as modulus."]
    #[inline(always)]
    pub fn is_order_n(&self) -> bool {
        *self == MOD_BASE::OrderN
    }
    #[doc = "Use field prime p as modulus."]
    #[inline(always)]
    pub fn is_prime_p(&self) -> bool {
        *self == MOD_BASE::PrimeP
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, MOD_BASE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Use curve order n as modulus."]
    #[inline(always)]
    pub fn order_n(self) -> &'a mut REG::W {
        self.variant(MOD_BASE::OrderN)
    }
    #[doc = "Use field prime p as modulus."]
    #[inline(always)]
    pub fn prime_p(self) -> &'a mut REG::W {
        self.variant(MOD_BASE::PrimeP)
    }
}
#[doc = "Configures the work mode of ECC Accelerator.\\\\ 0: Point Multi mode\\\\ 1: Reserved\\\\ 2: Point Verif mode\\\\ 3: Point Verif + Multi mode\\\\ 4: Jacobian Point Multi mode\\\\ 5: Reserved\\\\ 6: Jacobian Point Verif mode\\\\ 7: Point Verif + Jacobian Point Multi mode\\\\ 8: Mod Add mode\\\\ 9. Mod Sub mode\\\\ 10: Mod Multi mode\\\\ 11: Mod Div mode\\\\\n\nValue on reset: 0"]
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
    #[doc = "5: Point addition mode."]
    PointAdd                   = 5,
    #[doc = "6: Jacobian point verification mode."]
    JacobianVerify             = 6,
    #[doc = "7: Affine point verification followed by Jacobian point multiplication mode."]
    VerifyThenJacobianPointMul = 7,
    #[doc = "8: Modular addition mode."]
    ModAdd                     = 8,
    #[doc = "9: Modular subtraction mode."]
    ModSub                     = 9,
    #[doc = "10: Modular multiplication mode."]
    ModMul                     = 10,
    #[doc = "11: Modular division mode."]
    ModDiv                     = 11,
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
            5 => Some(WORK_MODE::PointAdd),
            6 => Some(WORK_MODE::JacobianVerify),
            7 => Some(WORK_MODE::VerifyThenJacobianPointMul),
            8 => Some(WORK_MODE::ModAdd),
            9 => Some(WORK_MODE::ModSub),
            10 => Some(WORK_MODE::ModMul),
            11 => Some(WORK_MODE::ModDiv),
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
    #[doc = "Point addition mode."]
    #[inline(always)]
    pub fn is_point_add(&self) -> bool {
        *self == WORK_MODE::PointAdd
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
    #[doc = "Modular addition mode."]
    #[inline(always)]
    pub fn is_mod_add(&self) -> bool {
        *self == WORK_MODE::ModAdd
    }
    #[doc = "Modular subtraction mode."]
    #[inline(always)]
    pub fn is_mod_sub(&self) -> bool {
        *self == WORK_MODE::ModSub
    }
    #[doc = "Modular multiplication mode."]
    #[inline(always)]
    pub fn is_mod_mul(&self) -> bool {
        *self == WORK_MODE::ModMul
    }
    #[doc = "Modular division mode."]
    #[inline(always)]
    pub fn is_mod_div(&self) -> bool {
        *self == WORK_MODE::ModDiv
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 4, WORK_MODE>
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
    #[doc = "Point addition mode."]
    #[inline(always)]
    pub fn point_add(self) -> &'a mut REG::W {
        self.variant(WORK_MODE::PointAdd)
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
    #[doc = "Modular addition mode."]
    #[inline(always)]
    pub fn mod_add(self) -> &'a mut REG::W {
        self.variant(WORK_MODE::ModAdd)
    }
    #[doc = "Modular subtraction mode."]
    #[inline(always)]
    pub fn mod_sub(self) -> &'a mut REG::W {
        self.variant(WORK_MODE::ModSub)
    }
    #[doc = "Modular multiplication mode."]
    #[inline(always)]
    pub fn mod_mul(self) -> &'a mut REG::W {
        self.variant(WORK_MODE::ModMul)
    }
    #[doc = "Modular division mode."]
    #[inline(always)]
    pub fn mod_div(self) -> &'a mut REG::W {
        self.variant(WORK_MODE::ModDiv)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Configures whether to start calculation of ECC Accelerator. This bit will be self-cleared after the calculation is done. \\\\ 0: No effect\\\\ 1: Start calculation of ECC Accelerator\\\\"]
    #[inline(always)]
    pub fn start(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 2:3 - Configures the key length mode bit of ECC Accelerator. \\\\ 0: P-192\\\\ 1: P-256\\\\ 2: P-384\\\\ 3: SM2.\\\\"]
    #[inline(always)]
    pub fn key_length(&self) -> crate::FieldReader<KEY_LENGTH> {
        <crate::FieldReader<KEY_LENGTH>>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4 - Configures the mod base of mod operation, only valid in work_mode 8-11. \\\\ 0: n(order of curve)\\\\ 1: p(mod base of curve)\\\\"]
    #[inline(always)]
    pub fn mod_base(&self) -> crate::BitReader<MOD_BASE> {
        <crate::BitReader<MOD_BASE>>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:8 - Configures the work mode of ECC Accelerator.\\\\ 0: Point Multi mode\\\\ 1: Reserved\\\\ 2: Point Verif mode\\\\ 3: Point Verif + Multi mode\\\\ 4: Jacobian Point Multi mode\\\\ 5: Reserved\\\\ 6: Jacobian Point Verif mode\\\\ 7: Point Verif + Jacobian Point Multi mode\\\\ 8: Mod Add mode\\\\ 9. Mod Sub mode\\\\ 10: Mod Multi mode\\\\ 11: Mod Div mode\\\\"]
    #[inline(always)]
    pub fn work_mode(&self) -> crate::FieldReader<WORK_MODE> {
        <crate::FieldReader<WORK_MODE>>::new(((self.bits >> 5) & 0x0f) as u8)
    }
    #[doc = "Bit 9 - Configures the security mode of ECC Accelerator.\\\\ 0: no secure function enabled.\\\\ 1: enable constant-time calculation in all point multiplication modes.\\\\"]
    #[inline(always)]
    pub fn security_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 29 - Represents the verification result of ECC Accelerator, valid only when calculation is done."]
    #[inline(always)]
    pub fn verification_result(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Configures whether to force on register clock gate. \\\\ 0: No effect\\\\ 1: Force on\\\\"]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Configures whether to force on ECC memory clock gate. \\\\ 0: No effect\\\\ 1: Force on\\\\"]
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
    #[doc = "Bit 0 - Configures whether to start calculation of ECC Accelerator. This bit will be self-cleared after the calculation is done. \\\\ 0: No effect\\\\ 1: Start calculation of ECC Accelerator\\\\"]
    #[inline(always)]
    pub fn start(&mut self) -> crate::BitWriter<'_, MULT_CONF_SPEC> {
        <crate::BitWriter<'_, MULT_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether to reset ECC Accelerator. \\\\ 0: No effect\\\\ 1: Reset\\\\"]
    #[inline(always)]
    pub fn reset(&mut self) -> crate::BitWriter<'_, MULT_CONF_SPEC> {
        <crate::BitWriter<'_, MULT_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:3 - Configures the key length mode bit of ECC Accelerator. \\\\ 0: P-192\\\\ 1: P-256\\\\ 2: P-384\\\\ 3: SM2.\\\\"]
    #[inline(always)]
    pub fn key_length(
        &mut self,
    ) -> crate::FieldWriter<'_, MULT_CONF_SPEC, 2, KEY_LENGTH, crate::Safe> {
        <crate::FieldWriter<'_, MULT_CONF_SPEC, 2, KEY_LENGTH, crate::Safe>>::new(self, 2)
    }
    #[doc = "Bit 4 - Configures the mod base of mod operation, only valid in work_mode 8-11. \\\\ 0: n(order of curve)\\\\ 1: p(mod base of curve)\\\\"]
    #[inline(always)]
    pub fn mod_base(&mut self) -> crate::BitWriter<'_, MULT_CONF_SPEC, MOD_BASE> {
        <crate::BitWriter<'_, MULT_CONF_SPEC, MOD_BASE>>::new(self, 4)
    }
    #[doc = "Bits 5:8 - Configures the work mode of ECC Accelerator.\\\\ 0: Point Multi mode\\\\ 1: Reserved\\\\ 2: Point Verif mode\\\\ 3: Point Verif + Multi mode\\\\ 4: Jacobian Point Multi mode\\\\ 5: Reserved\\\\ 6: Jacobian Point Verif mode\\\\ 7: Point Verif + Jacobian Point Multi mode\\\\ 8: Mod Add mode\\\\ 9. Mod Sub mode\\\\ 10: Mod Multi mode\\\\ 11: Mod Div mode\\\\"]
    #[inline(always)]
    pub fn work_mode(&mut self) -> crate::FieldWriter<'_, MULT_CONF_SPEC, 4, WORK_MODE> {
        <crate::FieldWriter<'_, MULT_CONF_SPEC, 4, WORK_MODE>>::new(self, 5)
    }
    #[doc = "Bit 9 - Configures the security mode of ECC Accelerator.\\\\ 0: no secure function enabled.\\\\ 1: enable constant-time calculation in all point multiplication modes.\\\\"]
    #[inline(always)]
    pub fn security_mode(&mut self) -> crate::BitWriter<'_, MULT_CONF_SPEC> {
        <crate::BitWriter<'_, MULT_CONF_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 30 - Configures whether to force on register clock gate. \\\\ 0: No effect\\\\ 1: Force on\\\\"]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, MULT_CONF_SPEC> {
        <crate::BitWriter<'_, MULT_CONF_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Configures whether to force on ECC memory clock gate. \\\\ 0: No effect\\\\ 1: Force on\\\\"]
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
}
