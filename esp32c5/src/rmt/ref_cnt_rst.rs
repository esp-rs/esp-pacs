#[doc = "Register `REF_CNT_RST` writer"]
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
    #[doc = "Bit 0 - This register is used to reset the clock divider of CHANNEL0."]
    #[inline(always)]
    pub fn tx_ref_cnt_rst(&mut self) -> crate::BitWriter<'_, REF_CNT_RST_SPEC> {
        <crate::BitWriter<'_, REF_CNT_RST_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - This register is used to reset the clock divider of CHANNEL1."]
    #[inline(always)]
    pub fn tx_ref_cnt_rst_ch1(&mut self) -> crate::BitWriter<'_, REF_CNT_RST_SPEC> {
        <crate::BitWriter<'_, REF_CNT_RST_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - This register is used to reset the clock divider of CHANNEL2."]
    #[inline(always)]
    pub fn rx_ref_cnt_rst_ch2(&mut self) -> crate::BitWriter<'_, REF_CNT_RST_SPEC> {
        <crate::BitWriter<'_, REF_CNT_RST_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - This register is used to reset the clock divider of CHANNEL3."]
    #[inline(always)]
    pub fn rx_ref_cnt_rst_ch3(&mut self) -> crate::BitWriter<'_, REF_CNT_RST_SPEC> {
        <crate::BitWriter<'_, REF_CNT_RST_SPEC>>::new(self, 3)
    }
}
#[doc = "`REF_CNT_RST` register"]
pub struct REF_CNT_RST_SPEC;
unsafe impl crate::RegisterSpec for REF_CNT_RST_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
