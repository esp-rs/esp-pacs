#[doc = "Register `CORE_DEBUG_RUNSTALL_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CORE_DEBUG_RUNSTALL_CONF` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to enable debug RunStall functionality between HP CPU and LP CPU.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn core_debug_runstall_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Software can read this field to get the runstall status of hp-core0. 1: stalled, 0: not stalled."]
    #[inline(always)]
    pub fn core0_runstalled(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Software can read this field to get the runstall status of hp-core1. 1: stalled, 0: not stalled."]
    #[inline(always)]
    pub fn core1_runstalled(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether or not to enable debug RunStall functionality between HP CPU and LP CPU.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn core_debug_runstall_enable(
        &mut self,
    ) -> crate::BitWriter<'_, CORE_DEBUG_RUNSTALL_CONF_SPEC> {
        <crate::BitWriter<'_, CORE_DEBUG_RUNSTALL_CONF_SPEC>>::new(self, 0)
    }
}
#[doc = "`CORE_DEBUG_RUNSTALL_CONF` register"]
pub struct CORE_DEBUG_RUNSTALL_CONF_SPEC;
unsafe impl crate::RegisterSpec for CORE_DEBUG_RUNSTALL_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
