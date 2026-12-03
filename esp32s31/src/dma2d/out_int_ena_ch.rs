#[doc = "Register `OUT_INT_ENA_CH%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT_INT_ENA_CH%s` writer"]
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
    #[doc = "Bit 0 - The interrupt enable bit for the OUT_DONE_CH_INT interrupt."]
    #[inline(always)]
    pub fn out_done_ch_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The interrupt enable bit for the OUT_EOF_CH_INT interrupt."]
    #[inline(always)]
    pub fn out_eof_ch_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The interrupt enable bit for the OUT_DSCR_ERR_CH_INT interrupt."]
    #[inline(always)]
    pub fn out_dscr_err_ch_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - The interrupt enable bit for the OUT_TOTAL_EOF_CH_INT interrupt."]
    #[inline(always)]
    pub fn out_total_eof_ch_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The interrupt enable bit for the OUTFIFO_OVF_L1_CH_INT interrupt."]
    #[inline(always)]
    pub fn outfifo_ovf_l1_ch_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - The interrupt enable bit for the OUTFIFO_UDF_L1_CH_INT interrupt."]
    #[inline(always)]
    pub fn outfifo_udf_l1_ch_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - The interrupt enable bit for the OUTFIFO_OVF_L2_CH_INT interrupt."]
    #[inline(always)]
    pub fn outfifo_ovf_l2_ch_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - The interrupt enable bit for the OUTFIFO_UDF_L2_CH_INT interrupt."]
    #[inline(always)]
    pub fn outfifo_udf_l2_ch_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - The interrupt enable bit for the OUTFIFO_OVF_L3_CH_INT interrupt."]
    #[inline(always)]
    pub fn outfifo_ovf_l3_ch_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - The interrupt enable bit for the OUTFIFO_UDF_L3_CH_INT interrupt."]
    #[inline(always)]
    pub fn outfifo_udf_l3_ch_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - The interrupt enable bit for the OUTFIFO_RO_OVF_CH_INT interrupt."]
    #[inline(always)]
    pub fn outfifo_ro_ovf_ch_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - The interrupt enable bit for the OUTFIFO_RO_UDF_CH_INT interrupt."]
    #[inline(always)]
    pub fn outfifo_ro_udf_ch_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - The interrupt enable bit for the OUT_DSCR_TASK_OVF_CH_INT interrupt."]
    #[inline(always)]
    pub fn out_dscr_task_ovf_ch_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - The interrupt enable bit for the OUT_DONE_CH_INT interrupt."]
    #[inline(always)]
    pub fn out_done_ch_int_ena(&mut self) -> crate::BitWriter<'_, OUT_INT_ENA_CH_SPEC> {
        <crate::BitWriter<'_, OUT_INT_ENA_CH_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - The interrupt enable bit for the OUT_EOF_CH_INT interrupt."]
    #[inline(always)]
    pub fn out_eof_ch_int_ena(&mut self) -> crate::BitWriter<'_, OUT_INT_ENA_CH_SPEC> {
        <crate::BitWriter<'_, OUT_INT_ENA_CH_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - The interrupt enable bit for the OUT_DSCR_ERR_CH_INT interrupt."]
    #[inline(always)]
    pub fn out_dscr_err_ch_int_ena(&mut self) -> crate::BitWriter<'_, OUT_INT_ENA_CH_SPEC> {
        <crate::BitWriter<'_, OUT_INT_ENA_CH_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - The interrupt enable bit for the OUT_TOTAL_EOF_CH_INT interrupt."]
    #[inline(always)]
    pub fn out_total_eof_ch_int_ena(&mut self) -> crate::BitWriter<'_, OUT_INT_ENA_CH_SPEC> {
        <crate::BitWriter<'_, OUT_INT_ENA_CH_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - The interrupt enable bit for the OUTFIFO_OVF_L1_CH_INT interrupt."]
    #[inline(always)]
    pub fn outfifo_ovf_l1_ch_int_ena(&mut self) -> crate::BitWriter<'_, OUT_INT_ENA_CH_SPEC> {
        <crate::BitWriter<'_, OUT_INT_ENA_CH_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - The interrupt enable bit for the OUTFIFO_UDF_L1_CH_INT interrupt."]
    #[inline(always)]
    pub fn outfifo_udf_l1_ch_int_ena(&mut self) -> crate::BitWriter<'_, OUT_INT_ENA_CH_SPEC> {
        <crate::BitWriter<'_, OUT_INT_ENA_CH_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - The interrupt enable bit for the OUTFIFO_OVF_L2_CH_INT interrupt."]
    #[inline(always)]
    pub fn outfifo_ovf_l2_ch_int_ena(&mut self) -> crate::BitWriter<'_, OUT_INT_ENA_CH_SPEC> {
        <crate::BitWriter<'_, OUT_INT_ENA_CH_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - The interrupt enable bit for the OUTFIFO_UDF_L2_CH_INT interrupt."]
    #[inline(always)]
    pub fn outfifo_udf_l2_ch_int_ena(&mut self) -> crate::BitWriter<'_, OUT_INT_ENA_CH_SPEC> {
        <crate::BitWriter<'_, OUT_INT_ENA_CH_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - The interrupt enable bit for the OUTFIFO_OVF_L3_CH_INT interrupt."]
    #[inline(always)]
    pub fn outfifo_ovf_l3_ch_int_ena(&mut self) -> crate::BitWriter<'_, OUT_INT_ENA_CH_SPEC> {
        <crate::BitWriter<'_, OUT_INT_ENA_CH_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - The interrupt enable bit for the OUTFIFO_UDF_L3_CH_INT interrupt."]
    #[inline(always)]
    pub fn outfifo_udf_l3_ch_int_ena(&mut self) -> crate::BitWriter<'_, OUT_INT_ENA_CH_SPEC> {
        <crate::BitWriter<'_, OUT_INT_ENA_CH_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - The interrupt enable bit for the OUTFIFO_RO_OVF_CH_INT interrupt."]
    #[inline(always)]
    pub fn outfifo_ro_ovf_ch_int_ena(&mut self) -> crate::BitWriter<'_, OUT_INT_ENA_CH_SPEC> {
        <crate::BitWriter<'_, OUT_INT_ENA_CH_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - The interrupt enable bit for the OUTFIFO_RO_UDF_CH_INT interrupt."]
    #[inline(always)]
    pub fn outfifo_ro_udf_ch_int_ena(&mut self) -> crate::BitWriter<'_, OUT_INT_ENA_CH_SPEC> {
        <crate::BitWriter<'_, OUT_INT_ENA_CH_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - The interrupt enable bit for the OUT_DSCR_TASK_OVF_CH_INT interrupt."]
    #[inline(always)]
    pub fn out_dscr_task_ovf_ch_int_ena(&mut self) -> crate::BitWriter<'_, OUT_INT_ENA_CH_SPEC> {
        <crate::BitWriter<'_, OUT_INT_ENA_CH_SPEC>>::new(self, 12)
    }
}
#[doc = "`OUT_INT_ENA_CH%s` register"]
pub struct OUT_INT_ENA_CH_SPEC;
unsafe impl crate::RegisterSpec for OUT_INT_ENA_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
