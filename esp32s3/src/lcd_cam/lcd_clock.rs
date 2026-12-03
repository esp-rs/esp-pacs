#[doc = "Register `LCD_CLOCK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LCD_CLOCK` writer"]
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
    #[doc = "Bits 0:5 - f<SUB>LCD_PCLK</SUB> = f<SUB>LCD_CLK</SUB>/(LCD_CAM_LCD_CLKCNT_N + 1) when LCD_CAM_LCD_CLK_EQU_SYSCLK is 0. Note: this field must not be configured to 0."]
    #[inline(always)]
    pub fn lcd_clkcnt_n(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bit 6 - 1: f<SUB>LCD_PCLK</SUB> = f<SUB>LCD_CLK</SUB>. 0: f<SUB>LCD_PCLK</SUB> = f<SUB>LCD_CLK</SUB>/(LCD_CAM_LCD_CLKCNT_N + 1)."]
    #[inline(always)]
    pub fn lcd_clk_equ_sysclk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - 1: LCD_PCLK line is high in idle. 0: LCD_PCLK line is low in idle."]
    #[inline(always)]
    pub fn lcd_ck_idle_edge(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - 1: LCD_PCLK is high in the first half clock cycle. 0: LCD_PCLK is low in the first half clock cycle."]
    #[inline(always)]
    pub fn lcd_ck_out_edge(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 9:16 - Integral LCD clock divider value."]
    #[inline(always)]
    pub fn lcd_clkm_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 0xff) as u8)
    }
    #[doc = "Bits 17:22 - Fractional clock divider numerator value."]
    #[inline(always)]
    pub fn lcd_clkm_div_b(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0x3f) as u8)
    }
    #[doc = "Bits 23:28 - Fractional clock divider denominator value."]
    #[inline(always)]
    pub fn lcd_clkm_div_a(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 0x3f) as u8)
    }
    #[doc = "Bits 29:30 - Select LCD module source clock. 0: clock source is disabled. 1: XTAL_CLK. 2: PLL_D2_CLK. 3: PLL_F160M_CLK."]
    #[inline(always)]
    pub fn lcd_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 3) as u8)
    }
    #[doc = "Bit 31 - Set this bit to force enable the clock for all configuration registers. Clock gate is not used."]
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
    #[doc = "Bits 0:5 - f<SUB>LCD_PCLK</SUB> = f<SUB>LCD_CLK</SUB>/(LCD_CAM_LCD_CLKCNT_N + 1) when LCD_CAM_LCD_CLK_EQU_SYSCLK is 0. Note: this field must not be configured to 0."]
    #[inline(always)]
    pub fn lcd_clkcnt_n(&mut self) -> crate::FieldWriter<'_, LCD_CLOCK_SPEC, 6> {
        <crate::FieldWriter<'_, LCD_CLOCK_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bit 6 - 1: f<SUB>LCD_PCLK</SUB> = f<SUB>LCD_CLK</SUB>. 0: f<SUB>LCD_PCLK</SUB> = f<SUB>LCD_CLK</SUB>/(LCD_CAM_LCD_CLKCNT_N + 1)."]
    #[inline(always)]
    pub fn lcd_clk_equ_sysclk(&mut self) -> crate::BitWriter<'_, LCD_CLOCK_SPEC> {
        <crate::BitWriter<'_, LCD_CLOCK_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - 1: LCD_PCLK line is high in idle. 0: LCD_PCLK line is low in idle."]
    #[inline(always)]
    pub fn lcd_ck_idle_edge(&mut self) -> crate::BitWriter<'_, LCD_CLOCK_SPEC> {
        <crate::BitWriter<'_, LCD_CLOCK_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - 1: LCD_PCLK is high in the first half clock cycle. 0: LCD_PCLK is low in the first half clock cycle."]
    #[inline(always)]
    pub fn lcd_ck_out_edge(&mut self) -> crate::BitWriter<'_, LCD_CLOCK_SPEC> {
        <crate::BitWriter<'_, LCD_CLOCK_SPEC>>::new(self, 8)
    }
    #[doc = "Bits 9:16 - Integral LCD clock divider value."]
    #[inline(always)]
    pub fn lcd_clkm_div_num(&mut self) -> crate::FieldWriter<'_, LCD_CLOCK_SPEC, 8> {
        <crate::FieldWriter<'_, LCD_CLOCK_SPEC, 8>>::new(self, 9)
    }
    #[doc = "Bits 17:22 - Fractional clock divider numerator value."]
    #[inline(always)]
    pub fn lcd_clkm_div_b(&mut self) -> crate::FieldWriter<'_, LCD_CLOCK_SPEC, 6> {
        <crate::FieldWriter<'_, LCD_CLOCK_SPEC, 6>>::new(self, 17)
    }
    #[doc = "Bits 23:28 - Fractional clock divider denominator value."]
    #[inline(always)]
    pub fn lcd_clkm_div_a(&mut self) -> crate::FieldWriter<'_, LCD_CLOCK_SPEC, 6> {
        <crate::FieldWriter<'_, LCD_CLOCK_SPEC, 6>>::new(self, 23)
    }
    #[doc = "Bits 29:30 - Select LCD module source clock. 0: clock source is disabled. 1: XTAL_CLK. 2: PLL_D2_CLK. 3: PLL_F160M_CLK."]
    #[inline(always)]
    pub fn lcd_clk_sel(&mut self) -> crate::FieldWriter<'_, LCD_CLOCK_SPEC, 2> {
        <crate::FieldWriter<'_, LCD_CLOCK_SPEC, 2>>::new(self, 29)
    }
    #[doc = "Bit 31 - Set this bit to force enable the clock for all configuration registers. Clock gate is not used."]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, LCD_CLOCK_SPEC> {
        <crate::BitWriter<'_, LCD_CLOCK_SPEC>>::new(self, 31)
    }
}
#[doc = "`LCD_CLOCK` register"]
pub struct LCD_CLOCK_SPEC;
unsafe impl crate::RegisterSpec for LCD_CLOCK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
