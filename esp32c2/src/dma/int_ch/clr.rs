#[doc = "Register `CLR` writer"]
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
    #[doc = "Bit 0 - Set this bit to clear the IN_DONE_CH_INT interrupt."]
    #[inline(always)]
    pub fn in_done(&mut self) -> crate::BitWriter1C<'_, CLR_SPEC> {
        <crate::BitWriter1C<'_, CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to clear the IN_SUC_EOF_CH_INT interrupt."]
    #[inline(always)]
    pub fn in_suc_eof(&mut self) -> crate::BitWriter1C<'_, CLR_SPEC> {
        <crate::BitWriter1C<'_, CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to clear the IN_ERR_EOF_CH_INT interrupt."]
    #[inline(always)]
    pub fn in_err_eof(&mut self) -> crate::BitWriter1C<'_, CLR_SPEC> {
        <crate::BitWriter1C<'_, CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to clear the OUT_DONE_CH_INT interrupt."]
    #[inline(always)]
    pub fn out_done(&mut self) -> crate::BitWriter1C<'_, CLR_SPEC> {
        <crate::BitWriter1C<'_, CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Set this bit to clear the OUT_EOF_CH_INT interrupt."]
    #[inline(always)]
    pub fn out_eof(&mut self) -> crate::BitWriter1C<'_, CLR_SPEC> {
        <crate::BitWriter1C<'_, CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Set this bit to clear the IN_DSCR_ERR_CH_INT interrupt."]
    #[inline(always)]
    pub fn in_dscr_err(&mut self) -> crate::BitWriter1C<'_, CLR_SPEC> {
        <crate::BitWriter1C<'_, CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Set this bit to clear the OUT_DSCR_ERR_CH_INT interrupt."]
    #[inline(always)]
    pub fn out_dscr_err(&mut self) -> crate::BitWriter1C<'_, CLR_SPEC> {
        <crate::BitWriter1C<'_, CLR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Set this bit to clear the IN_DSCR_EMPTY_CH_INT interrupt."]
    #[inline(always)]
    pub fn in_dscr_empty(&mut self) -> crate::BitWriter1C<'_, CLR_SPEC> {
        <crate::BitWriter1C<'_, CLR_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Set this bit to clear the OUT_TOTAL_EOF_CH_INT interrupt."]
    #[inline(always)]
    pub fn out_total_eof(&mut self) -> crate::BitWriter1C<'_, CLR_SPEC> {
        <crate::BitWriter1C<'_, CLR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Set this bit to clear the INFIFO_OVF_L1_CH_INT interrupt."]
    #[inline(always)]
    pub fn infifo_ovf(&mut self) -> crate::BitWriter1C<'_, CLR_SPEC> {
        <crate::BitWriter1C<'_, CLR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Set this bit to clear the INFIFO_UDF_L1_CH_INT interrupt."]
    #[inline(always)]
    pub fn infifo_udf(&mut self) -> crate::BitWriter1C<'_, CLR_SPEC> {
        <crate::BitWriter1C<'_, CLR_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Set this bit to clear the OUTFIFO_OVF_L1_CH_INT interrupt."]
    #[inline(always)]
    pub fn outfifo_ovf(&mut self) -> crate::BitWriter1C<'_, CLR_SPEC> {
        <crate::BitWriter1C<'_, CLR_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Set this bit to clear the OUTFIFO_UDF_L1_CH_INT interrupt."]
    #[inline(always)]
    pub fn outfifo_udf(&mut self) -> crate::BitWriter1C<'_, CLR_SPEC> {
        <crate::BitWriter1C<'_, CLR_SPEC>>::new(self, 12)
    }
}
#[doc = "`CLR` register"]
pub struct CLR_SPEC;
unsafe impl crate::RegisterSpec for CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0x1fff;
}
