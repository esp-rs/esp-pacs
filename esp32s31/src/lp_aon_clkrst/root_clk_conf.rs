#[doc = "Register `ROOT_CLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ROOT_CLK_CONF` writer"]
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
    #[doc = "Bits 23:25 - need_des"]
    #[inline(always)]
    pub fn slow_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 7) as u8)
    }
    #[doc = "Bits 26:27 - need_des"]
    #[inline(always)]
    pub fn fast_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn pll80m_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn xtal_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn fosc_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn ana_sel_ref_pll8m(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 23:25 - need_des"]
    #[inline(always)]
    pub fn slow_clk_sel(&mut self) -> crate::FieldWriter<'_, ROOT_CLK_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, ROOT_CLK_CONF_SPEC, 3>>::new(self, 23)
    }
    #[doc = "Bits 26:27 - need_des"]
    #[inline(always)]
    pub fn fast_clk_sel(&mut self) -> crate::FieldWriter<'_, ROOT_CLK_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, ROOT_CLK_CONF_SPEC, 2>>::new(self, 26)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn pll80m_clk_force_on(&mut self) -> crate::BitWriter<'_, ROOT_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, ROOT_CLK_CONF_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn xtal_clk_force_on(&mut self) -> crate::BitWriter<'_, ROOT_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, ROOT_CLK_CONF_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn fosc_clk_force_on(&mut self) -> crate::BitWriter<'_, ROOT_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, ROOT_CLK_CONF_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn ana_sel_ref_pll8m(&mut self) -> crate::BitWriter<'_, ROOT_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, ROOT_CLK_CONF_SPEC>>::new(self, 31)
    }
}
#[doc = "`ROOT_CLK_CONF` register"]
pub struct ROOT_CLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for ROOT_CLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0400_0000;
}
