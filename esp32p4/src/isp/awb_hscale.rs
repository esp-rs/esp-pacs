#[doc = "Register `AWB_HSCALE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AWB_HSCALE` writer"]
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
    #[doc = "Bits 0:11 - this field configures awb window right coordinate"]
    #[inline(always)]
    pub fn awb_rpoint(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 16:27 - this field configures awb window left coordinate"]
    #[inline(always)]
    pub fn awb_lpoint(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:11 - this field configures awb window right coordinate"]
    #[inline(always)]
    pub fn awb_rpoint(&mut self) -> crate::FieldWriter<'_, AWB_HSCALE_SPEC, 12, u16> {
        <crate::FieldWriter<'_, AWB_HSCALE_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:27 - this field configures awb window left coordinate"]
    #[inline(always)]
    pub fn awb_lpoint(&mut self) -> crate::FieldWriter<'_, AWB_HSCALE_SPEC, 12, u16> {
        <crate::FieldWriter<'_, AWB_HSCALE_SPEC, 12, u16>>::new(self, 16)
    }
}
#[doc = "`AWB_HSCALE` register"]
pub struct AWB_HSCALE_SPEC;
unsafe impl crate::RegisterSpec for AWB_HSCALE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x077f;
}
