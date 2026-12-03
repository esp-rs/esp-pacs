#[doc = "Register `LPCPU_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LPCPU_CTRL` writer"]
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
    #[doc = "Bit 2 - 1: force stall lpcpu 0: no change"]
    #[inline(always)]
    pub fn lpcpu_force_stall(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - 1: force reset lpcpu 0: no change"]
    #[inline(always)]
    pub fn lpcpu_force_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - 1: force no reset lpcpu 0: no change"]
    #[inline(always)]
    pub fn lpcpu_force_no_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - software sleep request config for lpcpu"]
    #[inline(always)]
    pub fn lpcpu_sw_sleep_req(&mut self) -> crate::BitWriter<'_, LPCPU_CTRL_SPEC> {
        <crate::BitWriter<'_, LPCPU_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - software wakeup request config for lpcpu"]
    #[inline(always)]
    pub fn lpcpu_sw_wakeup_req(&mut self) -> crate::BitWriter<'_, LPCPU_CTRL_SPEC> {
        <crate::BitWriter<'_, LPCPU_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - 1: force stall lpcpu 0: no change"]
    #[inline(always)]
    pub fn lpcpu_force_stall(&mut self) -> crate::BitWriter<'_, LPCPU_CTRL_SPEC> {
        <crate::BitWriter<'_, LPCPU_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - 1: force reset lpcpu 0: no change"]
    #[inline(always)]
    pub fn lpcpu_force_reset(&mut self) -> crate::BitWriter<'_, LPCPU_CTRL_SPEC> {
        <crate::BitWriter<'_, LPCPU_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - 1: force no reset lpcpu 0: no change"]
    #[inline(always)]
    pub fn lpcpu_force_no_reset(&mut self) -> crate::BitWriter<'_, LPCPU_CTRL_SPEC> {
        <crate::BitWriter<'_, LPCPU_CTRL_SPEC>>::new(self, 4)
    }
}
#[doc = "`LPCPU_CTRL` register"]
pub struct LPCPU_CTRL_SPEC;
unsafe impl crate::RegisterSpec for LPCPU_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
