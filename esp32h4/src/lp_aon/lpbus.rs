#[doc = "Register `LPBUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LPBUS` writer"]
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
    #[doc = "Bit 28 - get current lp memory bus fsm status"]
    #[inline(always)]
    pub fn fast_mem_mux_fsm_idle(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - get current lp memory bus mode"]
    #[inline(always)]
    pub fn fast_mem_mux_sel_status(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 31 - select lp memory bus is high speed mode or low speed mode 1: high speed from hp system ahb 0: low speed from lp system"]
    #[inline(always)]
    pub fn fast_mem_mux_sel(&self) -> crate::BitReader {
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
    #[doc = "Bit 30 - enable reg_fast_mem_sel configure 1: enable 0: no operation"]
    #[inline(always)]
    pub fn fast_mem_mux_sel_update(&mut self) -> crate::BitWriter<'_, LPBUS_SPEC> {
        <crate::BitWriter<'_, LPBUS_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - select lp memory bus is high speed mode or low speed mode 1: high speed from hp system ahb 0: low speed from lp system"]
    #[inline(always)]
    pub fn fast_mem_mux_sel(&mut self) -> crate::BitWriter<'_, LPBUS_SPEC> {
        <crate::BitWriter<'_, LPBUS_SPEC>>::new(self, 31)
    }
}
#[doc = "`LPBUS` register"]
pub struct LPBUS_SPEC;
unsafe impl crate::RegisterSpec for LPBUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xb000_0000;
}
