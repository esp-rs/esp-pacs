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
    #[doc = "Bit 0 - Write 1 to clear AHB_DMA_OUT_DONE_CH%s_INT."]
    #[inline(always)]
    pub fn out_done(&mut self) -> crate::BitWriter1C<'_, CLR_SPEC> {
        <crate::BitWriter1C<'_, CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Write 1 to clear AHB_DMA_OUT_EOF_CH%s_INT."]
    #[inline(always)]
    pub fn out_eof(&mut self) -> crate::BitWriter1C<'_, CLR_SPEC> {
        <crate::BitWriter1C<'_, CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Write 1 to clear AHB_DMA_OUT_DSCR_ERR_CH%s_INT."]
    #[inline(always)]
    pub fn out_dscr_err(&mut self) -> crate::BitWriter1C<'_, CLR_SPEC> {
        <crate::BitWriter1C<'_, CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Write 1 to clear AHB_DMA_OUT_TOTAL_EOF_CH%s_INT."]
    #[inline(always)]
    pub fn out_total_eof(&mut self) -> crate::BitWriter1C<'_, CLR_SPEC> {
        <crate::BitWriter1C<'_, CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Write 1 to clear AHB_DMA_OUTFIFO_OVF_CH%s_INT."]
    #[inline(always)]
    pub fn outfifo_ovf(&mut self) -> crate::BitWriter1C<'_, CLR_SPEC> {
        <crate::BitWriter1C<'_, CLR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Write 1 to clear AHB_DMA_OUTFIFO_UDF_CH%s_INT."]
    #[inline(always)]
    pub fn outfifo_udf(&mut self) -> crate::BitWriter1C<'_, CLR_SPEC> {
        <crate::BitWriter1C<'_, CLR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Write 1 to clear AHB_DMA_OUT_RESP_ERR_CH%s_INT."]
    #[inline(always)]
    pub fn out_ahbinf_resp_err(&mut self) -> crate::BitWriter1C<'_, CLR_SPEC> {
        <crate::BitWriter1C<'_, CLR_SPEC>>::new(self, 6)
    }
}
#[doc = "`CLR` register"]
pub struct CLR_SPEC;
unsafe impl crate::RegisterSpec for CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0x7f;
}
