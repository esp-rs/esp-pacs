#[doc = "Register `AWB_TH_LUM` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AWB_TH_LUM` writer"]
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
    #[doc = "Bits 0:9 - this field configures lower threshold of r+g+b"]
    #[inline(always)]
    pub fn awb_min_lum(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 16:25 - this field configures upper threshold of r+g+b"]
    #[inline(always)]
    pub fn awb_max_lum(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:9 - this field configures lower threshold of r+g+b"]
    #[inline(always)]
    pub fn awb_min_lum(&mut self) -> crate::FieldWriter<'_, AWB_TH_LUM_SPEC, 10, u16> {
        <crate::FieldWriter<'_, AWB_TH_LUM_SPEC, 10, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:25 - this field configures upper threshold of r+g+b"]
    #[inline(always)]
    pub fn awb_max_lum(&mut self) -> crate::FieldWriter<'_, AWB_TH_LUM_SPEC, 10, u16> {
        <crate::FieldWriter<'_, AWB_TH_LUM_SPEC, 10, u16>>::new(self, 16)
    }
}
#[doc = "`AWB_TH_LUM` register"]
pub struct AWB_TH_LUM_SPEC;
unsafe impl crate::RegisterSpec for AWB_TH_LUM_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x02fd_0000;
}
