#[doc = "Register `IO_INT_ENA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IO_INT_ENA` writer"]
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
    #[doc = "Bit 0 - Write 1 to enable CAL_DONE_INT."]
    #[inline(always)]
    pub fn cal_done_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Write 1 to enable DMA_ALL_CAL_DONE_INT."]
    #[inline(always)]
    pub fn dma_all_cal_done_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Write 1 to enable OUT_AFIFO_WOVF_INT."]
    #[inline(always)]
    pub fn out_afifo_wovf_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Write 1 to enable IN_AFIFO_RUDF_INT."]
    #[inline(always)]
    pub fn in_afifo_rudf_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Write 1 to enable ARG_NUM_ERR_INT."]
    #[inline(always)]
    pub fn arg_num_err_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Write 1 to enable CAL_DONE_INT."]
    #[inline(always)]
    pub fn cal_done_int_ena(&mut self) -> crate::BitWriter<'_, IO_INT_ENA_SPEC> {
        <crate::BitWriter<'_, IO_INT_ENA_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Write 1 to enable DMA_ALL_CAL_DONE_INT."]
    #[inline(always)]
    pub fn dma_all_cal_done_int_ena(&mut self) -> crate::BitWriter<'_, IO_INT_ENA_SPEC> {
        <crate::BitWriter<'_, IO_INT_ENA_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Write 1 to enable OUT_AFIFO_WOVF_INT."]
    #[inline(always)]
    pub fn out_afifo_wovf_int_ena(&mut self) -> crate::BitWriter<'_, IO_INT_ENA_SPEC> {
        <crate::BitWriter<'_, IO_INT_ENA_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Write 1 to enable IN_AFIFO_RUDF_INT."]
    #[inline(always)]
    pub fn in_afifo_rudf_int_ena(&mut self) -> crate::BitWriter<'_, IO_INT_ENA_SPEC> {
        <crate::BitWriter<'_, IO_INT_ENA_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Write 1 to enable ARG_NUM_ERR_INT."]
    #[inline(always)]
    pub fn arg_num_err_int_ena(&mut self) -> crate::BitWriter<'_, IO_INT_ENA_SPEC> {
        <crate::BitWriter<'_, IO_INT_ENA_SPEC>>::new(self, 4)
    }
}
#[doc = "`IO_INT_ENA` register"]
pub struct IO_INT_ENA_SPEC;
unsafe impl crate::RegisterSpec for IO_INT_ENA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
