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
    pub fn mod_base(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:8 - Configures the work mode of ECC Accelerator.\\\\ 0: Point Multi mode\\\\ 1: Reserved\\\\ 2: Point Verif mode\\\\ 3: Point Verif + Multi mode\\\\ 4: Jacobian Point Multi mode\\\\ 5: Reserved\\\\ 6: Jacobian Point Verif mode\\\\ 7: Point Verif + Jacobian Point Multi mode\\\\ 8: Mod Add mode\\\\ 9. Mod Sub mode\\\\ 10: Mod Multi mode\\\\ 11: Mod Div mode\\\\"]
    #[inline(always)]
    pub fn work_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x0f) as u8)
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
    pub fn mod_base(&mut self) -> crate::BitWriter<'_, MULT_CONF_SPEC> {
        <crate::BitWriter<'_, MULT_CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 5:8 - Configures the work mode of ECC Accelerator.\\\\ 0: Point Multi mode\\\\ 1: Reserved\\\\ 2: Point Verif mode\\\\ 3: Point Verif + Multi mode\\\\ 4: Jacobian Point Multi mode\\\\ 5: Reserved\\\\ 6: Jacobian Point Verif mode\\\\ 7: Point Verif + Jacobian Point Multi mode\\\\ 8: Mod Add mode\\\\ 9. Mod Sub mode\\\\ 10: Mod Multi mode\\\\ 11: Mod Div mode\\\\"]
    #[inline(always)]
    pub fn work_mode(&mut self) -> crate::FieldWriter<'_, MULT_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, MULT_CONF_SPEC, 4>>::new(self, 5)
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
