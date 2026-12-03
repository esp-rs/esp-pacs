#[doc = "Register `VID_HLINE_TIME` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `VID_HLINE_TIME` writer"]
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
    #[doc = "Bits 0:14 - NA"]
    #[inline(always)]
    pub fn vid_hline_time(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x7fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:14 - NA"]
    #[inline(always)]
    pub fn vid_hline_time(&mut self) -> crate::FieldWriter<'_, VID_HLINE_TIME_SPEC, 15, u16> {
        <crate::FieldWriter<'_, VID_HLINE_TIME_SPEC, 15, u16>>::new(self, 0)
    }
}
#[doc = "`VID_HLINE_TIME` register"]
pub struct VID_HLINE_TIME_SPEC;
unsafe impl crate::RegisterSpec for VID_HLINE_TIME_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
