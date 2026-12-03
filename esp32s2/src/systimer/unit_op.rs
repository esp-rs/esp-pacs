#[doc = "Register `UNIT%s_OP` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `UNIT%s_OP` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 30 - Check if it is valid to read out timer value from registers. 0: Not ready to read timer value from registers; 1: Ready to read timer value from registers"]
    #[inline(always)]
    pub fn value_valid(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 31 - Update system timer value to registers."]
    #[inline(always)]
    pub fn update(&mut self) -> crate::BitWriter<'_, UNIT_OP_SPEC> {
        <crate::BitWriter<'_, UNIT_OP_SPEC>>::new(self, 31)
    }
}
#[doc = "`UNIT%s_OP` register"]
pub struct UNIT_OP_SPEC;
unsafe impl crate::RegisterSpec for UNIT_OP_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
