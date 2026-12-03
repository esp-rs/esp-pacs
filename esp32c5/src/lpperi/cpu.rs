#[doc = "Register `CPU` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CPU` writer"]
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
    #[doc = "Bit 31 - disable lp cpu dbg bus 1: disable 0: enable"]
    #[inline(always)]
    pub fn lpcore_dbgm_unavaliable(&self) -> crate::BitReader {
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
    #[doc = "Bit 31 - disable lp cpu dbg bus 1: disable 0: enable"]
    #[inline(always)]
    pub fn lpcore_dbgm_unavaliable(&mut self) -> crate::BitWriter<'_, CPU_SPEC> {
        <crate::BitWriter<'_, CPU_SPEC>>::new(self, 31)
    }
}
#[doc = "`CPU` register"]
pub struct CPU_SPEC;
unsafe impl crate::RegisterSpec for CPU_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x8000_0000;
}
