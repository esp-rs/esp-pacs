#[doc = "Register `IOMUX_CLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IOMUX_CLK_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "set this field to select clock-source. 0: do not select anyone clock, 1: 80MHz, 2: FOSC, 3(default): XTAL.\n\nValue on reset: 3"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum IOMUX_FUNC_CLK_SEL {
    #[doc = "0: No clock selected."]
    None    = 0,
    #[doc = "1: PLL_F80M_CLK."]
    PllF80m = 1,
    #[doc = "2: RC_FAST_CLK."]
    RcFast  = 2,
    #[doc = "3: XTAL_CLK."]
    Xtal    = 3,
}
impl From<IOMUX_FUNC_CLK_SEL> for u8 {
    #[inline(always)]
    fn from(variant: IOMUX_FUNC_CLK_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for IOMUX_FUNC_CLK_SEL {
    type Ux = u8;
}
impl crate::IsEnum for IOMUX_FUNC_CLK_SEL {}
impl crate::FieldReader<IOMUX_FUNC_CLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> IOMUX_FUNC_CLK_SEL {
        match self.bits {
            0 => IOMUX_FUNC_CLK_SEL::None,
            1 => IOMUX_FUNC_CLK_SEL::PllF80m,
            2 => IOMUX_FUNC_CLK_SEL::RcFast,
            3 => IOMUX_FUNC_CLK_SEL::Xtal,
            _ => unreachable!(),
        }
    }
    #[doc = "No clock selected."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == IOMUX_FUNC_CLK_SEL::None
    }
    #[doc = "PLL_F80M_CLK."]
    #[inline(always)]
    pub fn is_pll_f80m(&self) -> bool {
        *self == IOMUX_FUNC_CLK_SEL::PllF80m
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == IOMUX_FUNC_CLK_SEL::RcFast
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == IOMUX_FUNC_CLK_SEL::Xtal
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, IOMUX_FUNC_CLK_SEL, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "No clock selected."]
    #[inline(always)]
    pub fn none(self) -> &'a mut REG::W {
        self.variant(IOMUX_FUNC_CLK_SEL::None)
    }
    #[doc = "PLL_F80M_CLK."]
    #[inline(always)]
    pub fn pll_f80m(self) -> &'a mut REG::W {
        self.variant(IOMUX_FUNC_CLK_SEL::PllF80m)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(IOMUX_FUNC_CLK_SEL::RcFast)
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(IOMUX_FUNC_CLK_SEL::Xtal)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 20:21 - set this field to select clock-source. 0: do not select anyone clock, 1: 80MHz, 2: FOSC, 3(default): XTAL."]
    #[inline(always)]
    pub fn iomux_func_clk_sel(&self) -> crate::FieldReader<IOMUX_FUNC_CLK_SEL> {
        <crate::FieldReader<IOMUX_FUNC_CLK_SEL>>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bit 22 - Set 1 to enable iomux function clock"]
    #[inline(always)]
    pub fn iomux_func_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 20:21 - set this field to select clock-source. 0: do not select anyone clock, 1: 80MHz, 2: FOSC, 3(default): XTAL."]
    #[inline(always)]
    pub fn iomux_func_clk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, IOMUX_CLK_CONF_SPEC, 2, IOMUX_FUNC_CLK_SEL, crate::Safe> {
        <crate::FieldWriter<'_, IOMUX_CLK_CONF_SPEC, 2, IOMUX_FUNC_CLK_SEL, crate::Safe>>::new(
            self, 20,
        )
    }
    #[doc = "Bit 22 - Set 1 to enable iomux function clock"]
    #[inline(always)]
    pub fn iomux_func_clk_en(&mut self) -> crate::BitWriter<'_, IOMUX_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, IOMUX_CLK_CONF_SPEC>>::new(self, 22)
    }
}
#[doc = "`IOMUX_CLK_CONF` register"]
pub struct IOMUX_CLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for IOMUX_CLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0070_0000;
}
