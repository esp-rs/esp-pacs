#[doc = "Register `PRO_CPU_RECORD_PDEBUGSTATUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PRO_CPU_RECORD_PDEBUGSTATUS` writer"]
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
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn record_pro_pdebugstatus(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn record_pdebugstatus_bbcause(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn record_pdebugstatus_insntype(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn record_pdebugstatus_bbcause(
        &mut self,
    ) -> crate::FieldWriter<'_, PRO_CPU_RECORD_PDEBUGSTATUS_SPEC, 6> {
        <crate::FieldWriter<'_, PRO_CPU_RECORD_PDEBUGSTATUS_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn record_pdebugstatus_insntype(
        &mut self,
    ) -> crate::FieldWriter<'_, PRO_CPU_RECORD_PDEBUGSTATUS_SPEC, 6> {
        <crate::FieldWriter<'_, PRO_CPU_RECORD_PDEBUGSTATUS_SPEC, 6>>::new(self, 0)
    }
}
#[doc = "`PRO_CPU_RECORD_PDEBUGSTATUS` register"]
pub struct PRO_CPU_RECORD_PDEBUGSTATUS_SPEC;
unsafe impl crate::RegisterSpec for PRO_CPU_RECORD_PDEBUGSTATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
