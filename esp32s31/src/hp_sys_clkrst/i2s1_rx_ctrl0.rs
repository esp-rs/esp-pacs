#[doc = "Register `I2S1_RX_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `I2S1_RX_CTRL0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "need_des\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CLK_SRC_SEL {
    #[doc = "0: XTAL_CLK."]
    Xtal     = 0,
    #[doc = "1: APLL_CLK."]
    Apll     = 1,
    #[doc = "2: RC_FAST_CLK."]
    RcFast   = 2,
    #[doc = "3: External I2S_MCLK_in."]
    External = 3,
}
impl From<CLK_SRC_SEL> for u8 {
    #[inline(always)]
    fn from(variant: CLK_SRC_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for CLK_SRC_SEL {
    type Ux = u8;
}
impl crate::IsEnum for CLK_SRC_SEL {}
impl crate::FieldReader<CLK_SRC_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> CLK_SRC_SEL {
        match self.bits {
            0 => CLK_SRC_SEL::Xtal,
            1 => CLK_SRC_SEL::Apll,
            2 => CLK_SRC_SEL::RcFast,
            3 => CLK_SRC_SEL::External,
            _ => unreachable!(),
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == CLK_SRC_SEL::Xtal
    }
    #[doc = "APLL_CLK."]
    #[inline(always)]
    pub fn is_apll(&self) -> bool {
        *self == CLK_SRC_SEL::Apll
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == CLK_SRC_SEL::RcFast
    }
    #[doc = "External I2S_MCLK_in."]
    #[inline(always)]
    pub fn is_external(&self) -> bool {
        *self == CLK_SRC_SEL::External
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, CLK_SRC_SEL, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(CLK_SRC_SEL::Xtal)
    }
    #[doc = "APLL_CLK."]
    #[inline(always)]
    pub fn apll(self) -> &'a mut REG::W {
        self.variant(CLK_SRC_SEL::Apll)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(CLK_SRC_SEL::RcFast)
    }
    #[doc = "External I2S_MCLK_in."]
    #[inline(always)]
    pub fn external(self) -> &'a mut REG::W {
        self.variant(CLK_SRC_SEL::External)
    }
}
#[doc = "need_des\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MST_CLK_SEL {
    #[doc = "0: Use RX clock as master clock."]
    Rx = 0,
    #[doc = "1: Use TX clock as master clock."]
    Tx = 1,
}
impl From<MST_CLK_SEL> for bool {
    #[inline(always)]
    fn from(variant: MST_CLK_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<MST_CLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> MST_CLK_SEL {
        match self.bits {
            false => MST_CLK_SEL::Rx,
            true => MST_CLK_SEL::Tx,
        }
    }
    #[doc = "Use RX clock as master clock."]
    #[inline(always)]
    pub fn is_rx(&self) -> bool {
        *self == MST_CLK_SEL::Rx
    }
    #[doc = "Use TX clock as master clock."]
    #[inline(always)]
    pub fn is_tx(&self) -> bool {
        *self == MST_CLK_SEL::Tx
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, MST_CLK_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Use RX clock as master clock."]
    #[inline(always)]
    pub fn rx(self) -> &'a mut REG::W {
        self.variant(MST_CLK_SEL::Rx)
    }
    #[doc = "Use TX clock as master clock."]
    #[inline(always)]
    pub fn tx(self) -> &'a mut REG::W {
        self.variant(MST_CLK_SEL::Tx)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn rx_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - need_des"]
    #[inline(always)]
    pub fn rx_clk_src_sel(&self) -> crate::FieldReader<CLK_SRC_SEL> {
        <crate::FieldReader<CLK_SRC_SEL>>::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bits 3:10 - need_des"]
    #[inline(always)]
    pub fn rx_div_n(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0xff) as u8)
    }
    #[doc = "Bit 11 - need_des"]
    #[inline(always)]
    pub fn mst_clk_sel(&self) -> crate::BitReader<MST_CLK_SEL> {
        <crate::BitReader<MST_CLK_SEL>>::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn rx_clk_en(&mut self) -> crate::BitWriter<'_, I2S1_RX_CTRL0_SPEC> {
        <crate::BitWriter<'_, I2S1_RX_CTRL0_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:2 - need_des"]
    #[inline(always)]
    pub fn rx_clk_src_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, I2S1_RX_CTRL0_SPEC, 2, CLK_SRC_SEL, crate::Safe> {
        <crate::FieldWriter<'_, I2S1_RX_CTRL0_SPEC, 2, CLK_SRC_SEL, crate::Safe>>::new(self, 1)
    }
    #[doc = "Bits 3:10 - need_des"]
    #[inline(always)]
    pub fn rx_div_n(&mut self) -> crate::FieldWriter<'_, I2S1_RX_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, I2S1_RX_CTRL0_SPEC, 8>>::new(self, 3)
    }
    #[doc = "Bit 11 - need_des"]
    #[inline(always)]
    pub fn mst_clk_sel(&mut self) -> crate::BitWriter<'_, I2S1_RX_CTRL0_SPEC, MST_CLK_SEL> {
        <crate::BitWriter<'_, I2S1_RX_CTRL0_SPEC, MST_CLK_SEL>>::new(self, 11)
    }
}
#[doc = "`I2S1_RX_CTRL0` register"]
pub struct I2S1_RX_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for I2S1_RX_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
