#[doc = "Register `ED_SCAN_DURATION` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ED_SCAN_DURATION` writer"]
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
    #[doc = "Bits 0:23"]
    #[inline(always)]
    pub fn ed_scan_duration(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x00ff_ffff)
    }
    #[doc = "Bits 24:27"]
    #[inline(always)]
    pub fn ed_scan_wait_dly(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:23"]
    #[inline(always)]
    pub fn ed_scan_duration(&mut self) -> crate::FieldWriter<'_, ED_SCAN_DURATION_SPEC, 24, u32> {
        <crate::FieldWriter<'_, ED_SCAN_DURATION_SPEC, 24, u32>>::new(self, 0)
    }
    #[doc = "Bits 24:27"]
    #[inline(always)]
    pub fn ed_scan_wait_dly(&mut self) -> crate::FieldWriter<'_, ED_SCAN_DURATION_SPEC, 4> {
        <crate::FieldWriter<'_, ED_SCAN_DURATION_SPEC, 4>>::new(self, 24)
    }
}
#[doc = "`ED_SCAN_DURATION` register"]
pub struct ED_SCAN_DURATION_SPEC;
unsafe impl crate::RegisterSpec for ED_SCAN_DURATION_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
