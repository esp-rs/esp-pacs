#[doc = "Register `TIMER` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TIMER` writer"]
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
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn lp_timer_rst_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn lp_timer_rst_en(&mut self) -> crate::BitWriter<'_, TIMER_SPEC> {
        <crate::BitWriter<'_, TIMER_SPEC>>::new(self, 31)
    }
}
#[doc = "`TIMER` register"]
pub struct TIMER_SPEC;
unsafe impl crate::RegisterSpec for TIMER_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
