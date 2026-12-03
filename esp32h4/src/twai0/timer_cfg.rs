#[doc = "Register `TIMER_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TIMER_CFG` writer"]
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
    #[doc = "Bit 0 - TWAI FD timer enable register. 1b0: Not enable 1b1: Enable timer"]
    #[inline(always)]
    pub fn timer_ce(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 8 - TWAI FD timer up/down count register. 1b0: Count-down 1b1: Count-up"]
    #[inline(always)]
    pub fn timer_up_dn(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 16:31 - TWAI FD timer count step register, step=reg_timer_step+1"]
    #[inline(always)]
    pub fn timer_step(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - TWAI FD timer enable register. 1b0: Not enable 1b1: Enable timer"]
    #[inline(always)]
    pub fn timer_ce(&mut self) -> crate::BitWriter<'_, TIMER_CFG_SPEC> {
        <crate::BitWriter<'_, TIMER_CFG_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - TWAI FD timer clear register. 1b0: Not enable 1b1: Enable to clear value"]
    #[inline(always)]
    pub fn timer_clr(&mut self) -> crate::BitWriter<'_, TIMER_CFG_SPEC> {
        <crate::BitWriter<'_, TIMER_CFG_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - TWAI FD timer set register. 1b0: Not enable 1b1: Enable to set value to ld_val."]
    #[inline(always)]
    pub fn timer_set(&mut self) -> crate::BitWriter<'_, TIMER_CFG_SPEC> {
        <crate::BitWriter<'_, TIMER_CFG_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 8 - TWAI FD timer up/down count register. 1b0: Count-down 1b1: Count-up"]
    #[inline(always)]
    pub fn timer_up_dn(&mut self) -> crate::BitWriter<'_, TIMER_CFG_SPEC> {
        <crate::BitWriter<'_, TIMER_CFG_SPEC>>::new(self, 8)
    }
    #[doc = "Bits 16:31 - TWAI FD timer count step register, step=reg_timer_step+1"]
    #[inline(always)]
    pub fn timer_step(&mut self) -> crate::FieldWriter<'_, TIMER_CFG_SPEC, 16, u16> {
        <crate::FieldWriter<'_, TIMER_CFG_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`TIMER_CFG` register"]
pub struct TIMER_CFG_SPEC;
unsafe impl crate::RegisterSpec for TIMER_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0100;
}
