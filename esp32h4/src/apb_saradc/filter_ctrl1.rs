#[doc = "Register `FILTER_CTRL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FILTER_CTRL1` writer"]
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
    #[doc = "Bits 26:28 - Factor of saradc filter1"]
    #[inline(always)]
    pub fn apb_saradc_filter_factor1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 7) as u8)
    }
    #[doc = "Bits 29:31 - Factor of saradc filter0"]
    #[inline(always)]
    pub fn apb_saradc_filter_factor0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 26:28 - Factor of saradc filter1"]
    #[inline(always)]
    pub fn apb_saradc_filter_factor1(&mut self) -> crate::FieldWriter<'_, FILTER_CTRL1_SPEC, 3> {
        <crate::FieldWriter<'_, FILTER_CTRL1_SPEC, 3>>::new(self, 26)
    }
    #[doc = "Bits 29:31 - Factor of saradc filter0"]
    #[inline(always)]
    pub fn apb_saradc_filter_factor0(&mut self) -> crate::FieldWriter<'_, FILTER_CTRL1_SPEC, 3> {
        <crate::FieldWriter<'_, FILTER_CTRL1_SPEC, 3>>::new(self, 29)
    }
}
#[doc = "`FILTER_CTRL1` register"]
pub struct FILTER_CTRL1_SPEC;
unsafe impl crate::RegisterSpec for FILTER_CTRL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
