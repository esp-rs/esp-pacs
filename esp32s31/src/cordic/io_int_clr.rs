#[doc = "Register `IO_INT_CLR` writer"]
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
    #[doc = "Bit 0 - Write 1 to clear CAL_DONE_INT."]
    #[inline(always)]
    pub fn cal_done_int_clr(&mut self) -> crate::BitWriter<'_, IO_INT_CLR_SPEC> {
        <crate::BitWriter<'_, IO_INT_CLR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Write 1 to clear DMA_ALL_CAL_DONE_INT."]
    #[inline(always)]
    pub fn dma_all_cal_done_int_clr(&mut self) -> crate::BitWriter<'_, IO_INT_CLR_SPEC> {
        <crate::BitWriter<'_, IO_INT_CLR_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Write 1 to clear OUT_AFIFO_WOVF_INT."]
    #[inline(always)]
    pub fn out_afifo_wovf_int_clr(&mut self) -> crate::BitWriter<'_, IO_INT_CLR_SPEC> {
        <crate::BitWriter<'_, IO_INT_CLR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Write 1 to clear IN_AFIFO_RUDF_INT."]
    #[inline(always)]
    pub fn in_afifo_rudf_int_clr(&mut self) -> crate::BitWriter<'_, IO_INT_CLR_SPEC> {
        <crate::BitWriter<'_, IO_INT_CLR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Write 1 to clear ARG_NUM_ERR_INT."]
    #[inline(always)]
    pub fn arg_num_err_int_clr(&mut self) -> crate::BitWriter<'_, IO_INT_CLR_SPEC> {
        <crate::BitWriter<'_, IO_INT_CLR_SPEC>>::new(self, 4)
    }
}
#[doc = "`IO_INT_CLR` register"]
pub struct IO_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for IO_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
