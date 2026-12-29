#[doc = "Register `CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "This bit is used to select clock source for the 4 timers . 2'd1: APB_CLK 2'd2: RTC8M_CLK 2'd3: XTAL_CLK\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum APB_CLK_SEL {
    #[doc = "0: No clock selected (reset default)."]
    None    = 0,
    #[doc = "1: PLL_F60M_CLK."]
    PllF60m = 1,
    #[doc = "2: RC_FAST_CLK."]
    RcFast  = 2,
    #[doc = "3: XTAL_CLK."]
    Xtal    = 3,
}
impl From<APB_CLK_SEL> for u8 {
    #[inline(always)]
    fn from(variant: APB_CLK_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for APB_CLK_SEL {
    type Ux = u8;
}
impl crate::IsEnum for APB_CLK_SEL {}
impl crate::FieldReader<APB_CLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> APB_CLK_SEL {
        match self.bits {
            0 => APB_CLK_SEL::None,
            1 => APB_CLK_SEL::PllF60m,
            2 => APB_CLK_SEL::RcFast,
            3 => APB_CLK_SEL::Xtal,
            _ => unreachable!(),
        }
    }
    #[doc = "No clock selected (reset default)."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == APB_CLK_SEL::None
    }
    #[doc = "PLL_F60M_CLK."]
    #[inline(always)]
    pub fn is_pll_f60m(&self) -> bool {
        *self == APB_CLK_SEL::PllF60m
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == APB_CLK_SEL::RcFast
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == APB_CLK_SEL::Xtal
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, APB_CLK_SEL, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "No clock selected (reset default)."]
    #[inline(always)]
    pub fn none(self) -> &'a mut REG::W {
        self.variant(APB_CLK_SEL::None)
    }
    #[doc = "PLL_F60M_CLK."]
    #[inline(always)]
    pub fn pll_f60m(self) -> &'a mut REG::W {
        self.variant(APB_CLK_SEL::PllF60m)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(APB_CLK_SEL::RcFast)
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(APB_CLK_SEL::Xtal)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - This bit is used to select clock source for the 4 timers . 2'd1: APB_CLK 2'd2: RTC8M_CLK 2'd3: XTAL_CLK"]
    #[inline(always)]
    pub fn apb_clk_sel(&self) -> crate::FieldReader<APB_CLK_SEL> {
        <crate::FieldReader<APB_CLK_SEL>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 31 - This bit is used to control clock. 1'b1: Force clock on for register. 1'h0: Support clock only when application writes registers."]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:1 - This bit is used to select clock source for the 4 timers . 2'd1: APB_CLK 2'd2: RTC8M_CLK 2'd3: XTAL_CLK"]
    #[inline(always)]
    pub fn apb_clk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, CONF_SPEC, 2, APB_CLK_SEL, crate::Safe> {
        <crate::FieldWriter<'_, CONF_SPEC, 2, APB_CLK_SEL, crate::Safe>>::new(self, 0)
    }
    #[doc = "Bit 31 - This bit is used to control clock. 1'b1: Force clock on for register. 1'h0: Support clock only when application writes registers."]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 31)
    }
}
#[doc = "`CONF` register"]
pub struct CONF_SPEC;
unsafe impl crate::RegisterSpec for CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
