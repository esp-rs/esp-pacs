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
    #[doc = "Bit 29 - Represents UNIT0 value is synchronized and valid."]
    #[inline(always)]
    pub fn value_valid(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 30 - Configures whether or not to update timer UNIT0, i.e., reads the UNIT0 count value to SYSTIMER_TIMER_UNIT0_VALUE_HI and SYSTIMER_TIMER_UNIT0_VALUE_LO. \\\\ 0: No effect\\\\ 1: Update timer UNIT0 \\\\"]
    #[inline(always)]
    pub fn update(&mut self) -> crate::BitWriter<'_, UNIT_OP_SPEC> {
        <crate::BitWriter<'_, UNIT_OP_SPEC>>::new(self, 30)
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
