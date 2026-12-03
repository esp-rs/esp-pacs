#[doc = "Register `AWB_VSCALE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AWB_VSCALE` writer"]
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
    #[doc = "Bits 0:11 - this field configures awb window bottom coordinate"]
    #[inline(always)]
    pub fn awb_bpoint(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 16:27 - this field configures awb window top coordinate"]
    #[inline(always)]
    pub fn awb_tpoint(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:11 - this field configures awb window bottom coordinate"]
    #[inline(always)]
    pub fn awb_bpoint(&mut self) -> crate::FieldWriter<'_, AWB_VSCALE_SPEC, 12, u16> {
        <crate::FieldWriter<'_, AWB_VSCALE_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:27 - this field configures awb window top coordinate"]
    #[inline(always)]
    pub fn awb_tpoint(&mut self) -> crate::FieldWriter<'_, AWB_VSCALE_SPEC, 12, u16> {
        <crate::FieldWriter<'_, AWB_VSCALE_SPEC, 12, u16>>::new(self, 16)
    }
}
#[doc = "`AWB_VSCALE` register"]
pub struct AWB_VSCALE_SPEC;
unsafe impl crate::RegisterSpec for AWB_VSCALE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0437;
}
