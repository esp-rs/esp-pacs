#[doc = "Register `PRO_CPU_RECORD_PDEBUGDATA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PRO_CPU_RECORD_PDEBUGDATA` writer"]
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
    pub fn record_pro_pdebugdata(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn record_pdebugdata_dep_other(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 0:4"]
    #[inline(always)]
    pub fn record_pdebugdata_excvec(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn record_pdebugdata_insntype_sr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn record_pdebugdata_insntype_rer(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_buff(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn record_pdebugdata_insntype_wer(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_buffconfl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 2:13"]
    #[inline(always)]
    pub fn record_pdebugdata_insntype_er(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 2) & 0x0fff) as u16)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_dcm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_lsu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_icm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_irambusy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn record_pdebugdata_dep_lsu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_ipif(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn record_pdebugdata_insntype_rsr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_tie(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn record_pdebugdata_insntype_wsr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_run(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn record_pdebugdata_insntype_xsr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn record_pdebugdata_dep_str(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn record_pdebugdata_dep(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_bpifetch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_l32r(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_lsproc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_bpload(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn record_pdebugdata_dep_memw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 16:21"]
    #[inline(always)]
    pub fn record_pdebugdata_exccause(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x3f) as u8)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_bankconfl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn record_pdebugdata_dep_halt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_itermul(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_iterdiv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn record_pdebugdata_dep_other(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 0:4"]
    #[inline(always)]
    pub fn record_pdebugdata_excvec(
        &mut self,
    ) -> crate::FieldWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC, 5> {
        <crate::FieldWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC, 5>>::new(self, 0)
    }
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn record_pdebugdata_insntype_sr(
        &mut self,
    ) -> crate::FieldWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC, 8> {
        <crate::FieldWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn record_pdebugdata_insntype_rer(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_buff(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn record_pdebugdata_insntype_wer(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_buffconfl(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 2:13"]
    #[inline(always)]
    pub fn record_pdebugdata_insntype_er(
        &mut self,
    ) -> crate::FieldWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC, 12, u16> {
        <crate::FieldWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC, 12, u16>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_dcm(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_lsu(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_icm(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_irambusy(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn record_pdebugdata_dep_lsu(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_ipif(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn record_pdebugdata_insntype_rsr(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_tie(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn record_pdebugdata_insntype_wsr(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_run(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn record_pdebugdata_insntype_xsr(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn record_pdebugdata_dep_str(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn record_pdebugdata_dep(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_bpifetch(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_l32r(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_lsproc(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_bpload(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn record_pdebugdata_dep_memw(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 16:21"]
    #[inline(always)]
    pub fn record_pdebugdata_exccause(
        &mut self,
    ) -> crate::FieldWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC, 6> {
        <crate::FieldWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC, 6>>::new(self, 16)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_bankconfl(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn record_pdebugdata_dep_halt(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_itermul(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn record_pdebugdata_stall_iterdiv(
        &mut self,
    ) -> crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC> {
        <crate::BitWriter<'_, PRO_CPU_RECORD_PDEBUGDATA_SPEC>>::new(self, 19)
    }
}
#[doc = "`PRO_CPU_RECORD_PDEBUGDATA` register"]
pub struct PRO_CPU_RECORD_PDEBUGDATA_SPEC;
unsafe impl crate::RegisterSpec for PRO_CPU_RECORD_PDEBUGDATA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
