#[doc = "Register `AE_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AE_CTRL` writer"]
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
    #[doc = "Bit 1 - this field configures ae input data source, 0: data from median, 1: data from gama"]
    #[inline(always)]
    pub fn ae_select(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - write 1 to this bit triggers one statistic event"]
    #[inline(always)]
    pub fn ae_update(&mut self) -> crate::BitWriter<'_, AE_CTRL_SPEC> {
        <crate::BitWriter<'_, AE_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - this field configures ae input data source, 0: data from median, 1: data from gama"]
    #[inline(always)]
    pub fn ae_select(&mut self) -> crate::BitWriter<'_, AE_CTRL_SPEC> {
        <crate::BitWriter<'_, AE_CTRL_SPEC>>::new(self, 1)
    }
}
#[doc = "`AE_CTRL` register"]
pub struct AE_CTRL_SPEC;
unsafe impl crate::RegisterSpec for AE_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
