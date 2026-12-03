#[doc = "Register `VDD_SOURCE_CNTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `VDD_SOURCE_CNTL` writer"]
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
    #[doc = "Bits 0:7 - need_des"]
    #[inline(always)]
    pub fn detmode_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - need_des"]
    #[inline(always)]
    pub fn vgood_event_record(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - need_des"]
    #[inline(always)]
    pub fn bod_source_ena(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - need_des"]
    #[inline(always)]
    pub fn detmode_sel(&mut self) -> crate::FieldWriter<'_, VDD_SOURCE_CNTL_SPEC, 8> {
        <crate::FieldWriter<'_, VDD_SOURCE_CNTL_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 16:23 - need_des"]
    #[inline(always)]
    pub fn vbat_event_record_clr(&mut self) -> crate::FieldWriter<'_, VDD_SOURCE_CNTL_SPEC, 8> {
        <crate::FieldWriter<'_, VDD_SOURCE_CNTL_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31 - need_des"]
    #[inline(always)]
    pub fn bod_source_ena(&mut self) -> crate::FieldWriter<'_, VDD_SOURCE_CNTL_SPEC, 8> {
        <crate::FieldWriter<'_, VDD_SOURCE_CNTL_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`VDD_SOURCE_CNTL` register"]
pub struct VDD_SOURCE_CNTL_SPEC;
unsafe impl crate::RegisterSpec for VDD_SOURCE_CNTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0400_00ff;
}
