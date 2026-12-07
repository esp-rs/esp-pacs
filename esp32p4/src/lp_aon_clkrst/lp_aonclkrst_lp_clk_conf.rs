#[doc = "Register `LP_AONCLKRST_LP_CLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_AONCLKRST_LP_CLK_CONF` writer"]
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
    #[doc = "Bits 0:1 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_slow_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_fast_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:9 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_lp_peri_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x3f) as u8)
    }
    #[doc = "Bit 10 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_ana_sel_ref_pll8m(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_slow_clk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, LP_AONCLKRST_LP_CLK_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, LP_AONCLKRST_LP_CLK_CONF_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_fast_clk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, LP_AONCLKRST_LP_CLK_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, LP_AONCLKRST_LP_CLK_CONF_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 4:9 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_lp_peri_div_num(
        &mut self,
    ) -> crate::FieldWriter<'_, LP_AONCLKRST_LP_CLK_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, LP_AONCLKRST_LP_CLK_CONF_SPEC, 6>>::new(self, 4)
    }
    #[doc = "Bit 10 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_ana_sel_ref_pll8m(
        &mut self,
    ) -> crate::BitWriter<'_, LP_AONCLKRST_LP_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_LP_CLK_CONF_SPEC>>::new(self, 10)
    }
}
#[doc = "`LP_AONCLKRST_LP_CLK_CONF` register"]
pub struct LP_AONCLKRST_LP_CLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for LP_AONCLKRST_LP_CLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x04;
}
