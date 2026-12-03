#[doc = "Register `CHNL0_INT_ENA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CHNL0_INT_ENA` writer"]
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
    #[doc = "Bit 0 - This is the enable bit for reg_out_cnt_eof_int_st register."]
    #[inline(always)]
    pub fn chnl0_outcnt_eof_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - This is the enable bit for reg_outfifo_eof_int_st register."]
    #[inline(always)]
    pub fn chnl0_outfifo_eof_int_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - This is the enable bit for reg_out_cnt_eof_int_st register."]
    #[inline(always)]
    pub fn chnl0_outcnt_eof_int_ena(&mut self) -> crate::BitWriter<'_, CHNL0_INT_ENA_SPEC> {
        <crate::BitWriter<'_, CHNL0_INT_ENA_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - This is the enable bit for reg_outfifo_eof_int_st register."]
    #[inline(always)]
    pub fn chnl0_outfifo_eof_int_ena(&mut self) -> crate::BitWriter<'_, CHNL0_INT_ENA_SPEC> {
        <crate::BitWriter<'_, CHNL0_INT_ENA_SPEC>>::new(self, 1)
    }
}
#[doc = "`CHNL0_INT_ENA` register"]
pub struct CHNL0_INT_ENA_SPEC;
unsafe impl crate::RegisterSpec for CHNL0_INT_ENA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
