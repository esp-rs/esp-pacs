#[doc = "Register `SYS_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SYS_CFG` writer"]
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
    #[doc = "Bits 0:7 - get fib reg information"]
    #[inline(always)]
    pub fn fib(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 29 - get force download mode status"]
    #[inline(always)]
    pub fn force_download_boot_status(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - enable chip entry download mode or not 1: enable 0: no operation"]
    #[inline(always)]
    pub fn force_download_boot(&self) -> crate::BitReader {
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
    #[doc = "Bit 30 - enable chip entry download mode or not 1: enable 0: no operation"]
    #[inline(always)]
    pub fn force_download_boot(&mut self) -> crate::BitWriter<'_, SYS_CFG_SPEC> {
        <crate::BitWriter<'_, SYS_CFG_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - enable hp system reset by software or not 1: reset 0: no operation"]
    #[inline(always)]
    pub fn hpsys_sw_reset(&mut self) -> crate::BitWriter<'_, SYS_CFG_SPEC> {
        <crate::BitWriter<'_, SYS_CFG_SPEC>>::new(self, 31)
    }
}
#[doc = "`SYS_CFG` register"]
pub struct SYS_CFG_SPEC;
unsafe impl crate::RegisterSpec for SYS_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xff;
}
