#[doc = "Register `OUT_INT_CLR_CH%s` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to clear the OUT_DONE_CH_INT interrupt."]
    #[inline(always)]
    pub fn out_done_ch_int_clr(&mut self) -> crate::BitWriter<'_, OUT_INT_CLR_CH_SPEC> {
        <crate::BitWriter<'_, OUT_INT_CLR_CH_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to clear the OUT_EOF_CH_INT interrupt."]
    #[inline(always)]
    pub fn out_eof_ch_int_clr(&mut self) -> crate::BitWriter<'_, OUT_INT_CLR_CH_SPEC> {
        <crate::BitWriter<'_, OUT_INT_CLR_CH_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to clear the OUT_DSCR_ERR_CH_INT interrupt."]
    #[inline(always)]
    pub fn out_dscr_err_ch_int_clr(&mut self) -> crate::BitWriter<'_, OUT_INT_CLR_CH_SPEC> {
        <crate::BitWriter<'_, OUT_INT_CLR_CH_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to clear the OUT_TOTAL_EOF_CH_INT interrupt."]
    #[inline(always)]
    pub fn out_total_eof_ch_int_clr(&mut self) -> crate::BitWriter<'_, OUT_INT_CLR_CH_SPEC> {
        <crate::BitWriter<'_, OUT_INT_CLR_CH_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Set this bit to clear the OUTFIFO_OVF_L1_CH_INT interrupt."]
    #[inline(always)]
    pub fn outfifo_ovf_l1_ch_int_clr(&mut self) -> crate::BitWriter<'_, OUT_INT_CLR_CH_SPEC> {
        <crate::BitWriter<'_, OUT_INT_CLR_CH_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Set this bit to clear the OUTFIFO_UDF_L1_CH_INT interrupt."]
    #[inline(always)]
    pub fn outfifo_udf_l1_ch_int_clr(&mut self) -> crate::BitWriter<'_, OUT_INT_CLR_CH_SPEC> {
        <crate::BitWriter<'_, OUT_INT_CLR_CH_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Set this bit to clear the OUTFIFO_OVF_L2_CH_INT interrupt."]
    #[inline(always)]
    pub fn outfifo_ovf_l2_ch_int_clr(&mut self) -> crate::BitWriter<'_, OUT_INT_CLR_CH_SPEC> {
        <crate::BitWriter<'_, OUT_INT_CLR_CH_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Set this bit to clear the OUTFIFO_UDF_L2_CH_INT interrupt."]
    #[inline(always)]
    pub fn outfifo_udf_l2_ch_int_clr(&mut self) -> crate::BitWriter<'_, OUT_INT_CLR_CH_SPEC> {
        <crate::BitWriter<'_, OUT_INT_CLR_CH_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Set this bit to clear the OUTFIFO_OVF_L3_CH_INT interrupt."]
    #[inline(always)]
    pub fn outfifo_ovf_l3_ch_int_clr(&mut self) -> crate::BitWriter<'_, OUT_INT_CLR_CH_SPEC> {
        <crate::BitWriter<'_, OUT_INT_CLR_CH_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Set this bit to clear the OUTFIFO_UDF_L3_CH_INT interrupt."]
    #[inline(always)]
    pub fn outfifo_udf_l3_ch_int_clr(&mut self) -> crate::BitWriter<'_, OUT_INT_CLR_CH_SPEC> {
        <crate::BitWriter<'_, OUT_INT_CLR_CH_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Set this bit to clear the OUTFIFO_RO_OVF_CH_INT interrupt."]
    #[inline(always)]
    pub fn outfifo_ro_ovf_ch_int_clr(&mut self) -> crate::BitWriter<'_, OUT_INT_CLR_CH_SPEC> {
        <crate::BitWriter<'_, OUT_INT_CLR_CH_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Set this bit to clear the OUTFIFO_RO_UDF_CH_INT interrupt."]
    #[inline(always)]
    pub fn outfifo_ro_udf_ch_int_clr(&mut self) -> crate::BitWriter<'_, OUT_INT_CLR_CH_SPEC> {
        <crate::BitWriter<'_, OUT_INT_CLR_CH_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Set this bit to clear the OUT_DSCR_TASK_OVF_CH_INT interrupt."]
    #[inline(always)]
    pub fn out_dscr_task_ovf_ch_int_clr(&mut self) -> crate::BitWriter<'_, OUT_INT_CLR_CH_SPEC> {
        <crate::BitWriter<'_, OUT_INT_CLR_CH_SPEC>>::new(self, 12)
    }
}
#[doc = "`OUT_INT_CLR_CH%s` register"]
pub struct OUT_INT_CLR_CH_SPEC;
unsafe impl crate::RegisterSpec for OUT_INT_CLR_CH_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
