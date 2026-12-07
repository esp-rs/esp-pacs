#[doc = "Register `PRO_CPU_RECORD_PDEBUGLS0STAT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PRO_CPU_RECORD_PDEBUGLS0STAT` writer"]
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
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn record_pro_pdebugls0stat(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn record_pdebugls0stat_type(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn record_pdebugls0stat_sz(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn record_pdebugls0stat_dtlbm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn record_pdebugls0stat_dcm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn record_pdebugls0stat_dch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn record_pdebugls0stat_uc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn record_pdebugls0stat_wb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn record_pdebugls0stat_coh(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:18"]
    #[inline(always)]
    pub fn record_pdebugls0stat_stcoh(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 3) as u8)
    }
    #[doc = "Bits 20:23"]
    #[inline(always)]
    pub fn record_pdebugls0stat_tgt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn record_pdebugls0stat_type(
        &mut self,
    ) -> crate::FieldWriter<'_, PRO_CPU_RECORD_PDEBUGLS0STAT_SPEC, 4> {
        <crate::FieldWriter<'_, PRO_CPU_RECORD_PDEBUGLS0STAT_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn record_pdebugls0stat_sz(
        &mut self,
    ) -> crate::FieldWriter<'_, PRO_CPU_RECORD_PDEBUGLS0STAT_SPEC, 4> {
        <crate::FieldWriter<'_, PRO_CPU_RECORD_PDEBUGLS0STAT_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn record_pdebugls0stat_dtlbm(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGLS0STAT_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGLS0STAT_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn record_pdebugls0stat_dcm(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGLS0STAT_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGLS0STAT_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn record_pdebugls0stat_dch(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGLS0STAT_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGLS0STAT_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn record_pdebugls0stat_uc(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGLS0STAT_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGLS0STAT_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn record_pdebugls0stat_wb(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGLS0STAT_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGLS0STAT_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn record_pdebugls0stat_coh(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGLS0STAT_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGLS0STAT_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:18"]
    #[inline(always)]
    pub fn record_pdebugls0stat_stcoh(
        &mut self,
    ) -> crate::FieldWriter<'_, PRO_CPU_RECORD_PDEBUGLS0STAT_SPEC, 2> {
        <crate::FieldWriter<'_, PRO_CPU_RECORD_PDEBUGLS0STAT_SPEC, 2>>::new(self, 17)
    }
    #[doc = "Bits 20:23"]
    #[inline(always)]
    pub fn record_pdebugls0stat_tgt(
        &mut self,
    ) -> crate::FieldWriter<'_, PRO_CPU_RECORD_PDEBUGLS0STAT_SPEC, 4> {
        <crate::FieldWriter<'_, PRO_CPU_RECORD_PDEBUGLS0STAT_SPEC, 4>>::new(self, 20)
    }
}
#[doc = "`PRO_CPU_RECORD_PDEBUGLS0STAT` register"]
pub struct PRO_CPU_RECORD_PDEBUGLS0STAT_SPEC;
unsafe impl crate::RegisterSpec for PRO_CPU_RECORD_PDEBUGLS0STAT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
