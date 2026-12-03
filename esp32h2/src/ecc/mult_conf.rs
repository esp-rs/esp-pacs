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
    #[doc = "Bit 3 - The mod base of mod operation, only valid in work_mode 8-11. 0: n(order of curve). 1: p(mod base of curve)"]
    #[inline(always)]
    pub fn mod_base(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:7 - The work mode bits of ECC Accelerator. 0: Point Mult Mode. 1: Reserved. 2: Point verification mode. 3: Point Verif+mult mode. 4: Jacobian Point Mult Mode. 5: Point Add Mode. 6: Jacobian Point Verification Mode. 7: Point Verif + Jacobian Mult Mode. 8: mod addition. 9. mod substraction. 10: mod multiplication. 11: mod division."]
    #[inline(always)]
    pub fn work_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn security_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 29 - The verification result bit of ECC Accelerator, only valid when calculation is done."]
    #[inline(always)]
    pub fn verification_result(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Write 1 to force on register clock gate."]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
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
    #[doc = "Bit 3 - The mod base of mod operation, only valid in work_mode 8-11. 0: n(order of curve). 1: p(mod base of curve)"]
    #[inline(always)]
    pub fn mod_base(&mut self) -> crate::BitWriter<'_, MULT_CONF_SPEC> {
        <crate::BitWriter<'_, MULT_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:7 - The work mode bits of ECC Accelerator. 0: Point Mult Mode. 1: Reserved. 2: Point verification mode. 3: Point Verif+mult mode. 4: Jacobian Point Mult Mode. 5: Point Add Mode. 6: Jacobian Point Verification Mode. 7: Point Verif + Jacobian Mult Mode. 8: mod addition. 9. mod substraction. 10: mod multiplication. 11: mod division."]
    #[inline(always)]
    pub fn work_mode(&mut self) -> crate::FieldWriter<'_, MULT_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, MULT_CONF_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bit 8 - Reserved"]
    #[inline(always)]
    pub fn security_mode(&mut self) -> crate::BitWriter<'_, MULT_CONF_SPEC> {
        <crate::BitWriter<'_, MULT_CONF_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 30 - Write 1 to force on register clock gate."]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, MULT_CONF_SPEC> {
        <crate::BitWriter<'_, MULT_CONF_SPEC>>::new(self, 30)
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
