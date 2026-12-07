#[doc = "Register `OPTIONS1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OPTIONS1` writer"]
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
    #[doc = "Bit 0 - Set this bit to force the chip to boot from the download mode."]
    #[inline(always)]
    pub fn force_download_boot(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to force the chip to boot from the download mode."]
    #[inline(always)]
    pub fn force_download_boot(&mut self) -> crate::BitWriter<'_, OPTIONS1_SPEC> {
        <crate::BitWriter<'_, OPTIONS1_SPEC>>::new(self, 0)
    }
}
#[doc = "`OPTIONS1` register"]
pub struct OPTIONS1_SPEC;
unsafe impl crate::RegisterSpec for OPTIONS1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
