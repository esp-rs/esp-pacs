#[doc = "Register `TX_CLKM_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TX_CLKM_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Select I2S Tx module source clock. 0: XTAL clock. 1: APLL. 2: CLK160. 3: I2S_MCLK_in.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TX_CLK_SEL {
    #[doc = "0: XTAL_CLK."]
    Xtal     = 0,
    #[doc = "1: PLL_D2_CLK (240 MHz when BBPLL is 480 MHz)."]
    PllD2    = 1,
    #[doc = "2: PLL_F160M_CLK."]
    PllF160m = 2,
    #[doc = "3: External I2S_MCLK_in."]
    MclkIn   = 3,
}
impl From<TX_CLK_SEL> for u8 {
    #[inline(always)]
    fn from(variant: TX_CLK_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TX_CLK_SEL {
    type Ux = u8;
}
impl crate::IsEnum for TX_CLK_SEL {}
impl crate::FieldReader<TX_CLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TX_CLK_SEL {
        match self.bits {
            0 => TX_CLK_SEL::Xtal,
            1 => TX_CLK_SEL::PllD2,
            2 => TX_CLK_SEL::PllF160m,
            3 => TX_CLK_SEL::MclkIn,
            _ => unreachable!(),
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == TX_CLK_SEL::Xtal
    }
    #[doc = "PLL_D2_CLK (240 MHz when BBPLL is 480 MHz)."]
    #[inline(always)]
    pub fn is_pll_d2(&self) -> bool {
        *self == TX_CLK_SEL::PllD2
    }
    #[doc = "PLL_F160M_CLK."]
    #[inline(always)]
    pub fn is_pll_f160m(&self) -> bool {
        *self == TX_CLK_SEL::PllF160m
    }
    #[doc = "External I2S_MCLK_in."]
    #[inline(always)]
    pub fn is_mclk_in(&self) -> bool {
        *self == TX_CLK_SEL::MclkIn
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, TX_CLK_SEL, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(TX_CLK_SEL::Xtal)
    }
    #[doc = "PLL_D2_CLK (240 MHz when BBPLL is 480 MHz)."]
    #[inline(always)]
    pub fn pll_d2(self) -> &'a mut REG::W {
        self.variant(TX_CLK_SEL::PllD2)
    }
    #[doc = "PLL_F160M_CLK."]
    #[inline(always)]
    pub fn pll_f160m(self) -> &'a mut REG::W {
        self.variant(TX_CLK_SEL::PllF160m)
    }
    #[doc = "External I2S_MCLK_in."]
    #[inline(always)]
    pub fn mclk_in(self) -> &'a mut REG::W {
        self.variant(TX_CLK_SEL::MclkIn)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:7 - Integral I2S TX clock divider value. f_I2S_CLK = f_I2S_CLK_S/(N+b/a). There will be (a-b) * n-div and b * (n+1)-div. So the average combination will be: for b <= a/2, z * \\[x * n-div + (n+1)-div\\] + y * n-div. For b > a/2, z * \\[n-div + x * (n+1)-div\\] + y * (n+1)-div."]
    #[inline(always)]
    pub fn tx_clkm_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 26 - I2S Tx module clock enable signal."]
    #[inline(always)]
    pub fn tx_clk_active(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bits 27:28 - Select I2S Tx module source clock. 0: XTAL clock. 1: APLL. 2: CLK160. 3: I2S_MCLK_in."]
    #[inline(always)]
    pub fn tx_clk_sel(&self) -> crate::FieldReader<TX_CLK_SEL> {
        <crate::FieldReader<TX_CLK_SEL>>::new(((self.bits >> 27) & 3) as u8)
    }
    #[doc = "Bit 29 - Set this bit to enable clk gate"]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Integral I2S TX clock divider value. f_I2S_CLK = f_I2S_CLK_S/(N+b/a). There will be (a-b) * n-div and b * (n+1)-div. So the average combination will be: for b <= a/2, z * \\[x * n-div + (n+1)-div\\] + y * n-div. For b > a/2, z * \\[n-div + x * (n+1)-div\\] + y * (n+1)-div."]
    #[inline(always)]
    pub fn tx_clkm_div_num(&mut self) -> crate::FieldWriter<'_, TX_CLKM_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, TX_CLKM_CONF_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 26 - I2S Tx module clock enable signal."]
    #[inline(always)]
    pub fn tx_clk_active(&mut self) -> crate::BitWriter<'_, TX_CLKM_CONF_SPEC> {
        <crate::BitWriter<'_, TX_CLKM_CONF_SPEC>>::new(self, 26)
    }
    #[doc = "Bits 27:28 - Select I2S Tx module source clock. 0: XTAL clock. 1: APLL. 2: CLK160. 3: I2S_MCLK_in."]
    #[inline(always)]
    pub fn tx_clk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, TX_CLKM_CONF_SPEC, 2, TX_CLK_SEL, crate::Safe> {
        <crate::FieldWriter<'_, TX_CLKM_CONF_SPEC, 2, TX_CLK_SEL, crate::Safe>>::new(self, 27)
    }
    #[doc = "Bit 29 - Set this bit to enable clk gate"]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, TX_CLKM_CONF_SPEC> {
        <crate::BitWriter<'_, TX_CLKM_CONF_SPEC>>::new(self, 29)
    }
}
#[doc = "`TX_CLKM_CONF` register"]
pub struct TX_CLKM_CONF_SPEC;
unsafe impl crate::RegisterSpec for TX_CLKM_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x02;
}
