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
    #[doc = "Bit 0 - reg_ref_cnt_rst_ch0."]
    #[inline(always)]
    pub fn ch0(&mut self) -> crate::BitWriter<'_, REF_CNT_RST_SPEC> {
        <crate::BitWriter<'_, REF_CNT_RST_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - reg_ref_cnt_rst_ch1."]
    #[inline(always)]
    pub fn ch1(&mut self) -> crate::BitWriter<'_, REF_CNT_RST_SPEC> {
        <crate::BitWriter<'_, REF_CNT_RST_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - reg_ref_cnt_rst_ch2."]
    #[inline(always)]
    pub fn ch2(&mut self) -> crate::BitWriter<'_, REF_CNT_RST_SPEC> {
        <crate::BitWriter<'_, REF_CNT_RST_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - reg_ref_cnt_rst_ch3."]
    #[inline(always)]
    pub fn ch3(&mut self) -> crate::BitWriter<'_, REF_CNT_RST_SPEC> {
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
