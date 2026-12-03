#[doc = "Register `DAC_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DAC_CONF` writer"]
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
    #[doc = "Bits 0:7 - Configures the division factor of the rising clock of the programming voltage (ramp-up slew rate be slower than 2.5V/250us, and ramp-up 10mV for one-cycle, so reg_dac_clk_div > fclk)."]
    #[inline(always)]
    pub fn dac_clk_div(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - Don't care."]
    #[inline(always)]
    pub fn dac_clk_pad_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 9:16 - Configures clock cycles for programming voltage to rise (VDDQ 2.5V, ramp-up 10mV for one-cycle). Measurement unit: a clock cycle divided by EFUSE_DAC_CLK_DIV."]
    #[inline(always)]
    pub fn dac_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 0xff) as u8)
    }
    #[doc = "Bit 17 - Configures whether to reduce the power supply of programming voltage.\\\\ 0: Not reduce\\\\ 1: Reduce\\\\"]
    #[inline(always)]
    pub fn oe_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Configures the division factor of the rising clock of the programming voltage (ramp-up slew rate be slower than 2.5V/250us, and ramp-up 10mV for one-cycle, so reg_dac_clk_div > fclk)."]
    #[inline(always)]
    pub fn dac_clk_div(&mut self) -> crate::FieldWriter<'_, DAC_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, DAC_CONF_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 8 - Don't care."]
    #[inline(always)]
    pub fn dac_clk_pad_sel(&mut self) -> crate::BitWriter<'_, DAC_CONF_SPEC> {
        <crate::BitWriter<'_, DAC_CONF_SPEC>>::new(self, 8)
    }
    #[doc = "Bits 9:16 - Configures clock cycles for programming voltage to rise (VDDQ 2.5V, ramp-up 10mV for one-cycle). Measurement unit: a clock cycle divided by EFUSE_DAC_CLK_DIV."]
    #[inline(always)]
    pub fn dac_num(&mut self) -> crate::FieldWriter<'_, DAC_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, DAC_CONF_SPEC, 8>>::new(self, 9)
    }
    #[doc = "Bit 17 - Configures whether to reduce the power supply of programming voltage.\\\\ 0: Not reduce\\\\ 1: Reduce\\\\"]
    #[inline(always)]
    pub fn oe_clr(&mut self) -> crate::BitWriter<'_, DAC_CONF_SPEC> {
        <crate::BitWriter<'_, DAC_CONF_SPEC>>::new(self, 17)
    }
}
#[doc = "`DAC_CONF` register"]
pub struct DAC_CONF_SPEC;
unsafe impl crate::RegisterSpec for DAC_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0001_fe18;
}
