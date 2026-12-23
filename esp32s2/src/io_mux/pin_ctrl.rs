#[doc = "Register `PIN_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PIN_CTRL` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Select power voltage for GPIO33 ~ GPIO37. 1: select VDD_SPI 1.8 V. 0: select VDD3P3_CPU 3.3 V.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PAD_POWER_CTRL {
    #[doc = "0: Select VDD3P3_CPU (3.3 V) for GPIO33-GPIO37."]
    Vdd3p3cpu = 0,
    #[doc = "1: Select VDD_SPI (1.8 V) for GPIO33-GPIO37."]
    VddSpi1v8 = 1,
}
impl From<PAD_POWER_CTRL> for bool {
    #[inline(always)]
    fn from(variant: PAD_POWER_CTRL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<PAD_POWER_CTRL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> PAD_POWER_CTRL {
        match self.bits {
            false => PAD_POWER_CTRL::Vdd3p3cpu,
            true => PAD_POWER_CTRL::VddSpi1v8,
        }
    }
    #[doc = "Select VDD3P3_CPU (3.3 V) for GPIO33-GPIO37."]
    #[inline(always)]
    pub fn is_vdd3p3cpu(&self) -> bool {
        *self == PAD_POWER_CTRL::Vdd3p3cpu
    }
    #[doc = "Select VDD_SPI (1.8 V) for GPIO33-GPIO37."]
    #[inline(always)]
    pub fn is_vdd_spi1v8(&self) -> bool {
        *self == PAD_POWER_CTRL::VddSpi1v8
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, PAD_POWER_CTRL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Select VDD3P3_CPU (3.3 V) for GPIO33-GPIO37."]
    #[inline(always)]
    pub fn vdd3p3cpu(self) -> &'a mut REG::W {
        self.variant(PAD_POWER_CTRL::Vdd3p3cpu)
    }
    #[doc = "Select VDD_SPI (1.8 V) for GPIO33-GPIO37."]
    #[inline(always)]
    pub fn vdd_spi1v8(self) -> &'a mut REG::W {
        self.variant(PAD_POWER_CTRL::VddSpi1v8)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:3 - Configure I2S0 clock output. 0: output I2S0 clock to CLK_OUT1. 15: disabled."]
    #[inline(always)]
    pub fn pin_clk_out1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Configure I2S0 clock output. 0: output I2S0 clock to CLK_OUT2. 15: disabled."]
    #[inline(always)]
    pub fn pin_clk_out2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - Configure I2S0 clock output. 0: output I2S0 clock to CLK_OUT3. 15: disabled."]
    #[inline(always)]
    pub fn pin_clk_out3(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:14 - IO pin power switch delay, delay unit is one APB clock."]
    #[inline(always)]
    pub fn switch_prt_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bit 15 - Select power voltage for GPIO33 ~ GPIO37. 1: select VDD_SPI 1.8 V. 0: select VDD3P3_CPU 3.3 V."]
    #[inline(always)]
    pub fn pad_power_ctrl(&self) -> crate::BitReader<PAD_POWER_CTRL> {
        <crate::BitReader<PAD_POWER_CTRL>>::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Configure I2S0 clock output. 0: output I2S0 clock to CLK_OUT1. 15: disabled."]
    #[inline(always)]
    pub fn pin_clk_out1(&mut self) -> crate::FieldWriter<'_, PIN_CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, PIN_CTRL_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - Configure I2S0 clock output. 0: output I2S0 clock to CLK_OUT2. 15: disabled."]
    #[inline(always)]
    pub fn pin_clk_out2(&mut self) -> crate::FieldWriter<'_, PIN_CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, PIN_CTRL_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bits 8:11 - Configure I2S0 clock output. 0: output I2S0 clock to CLK_OUT3. 15: disabled."]
    #[inline(always)]
    pub fn pin_clk_out3(&mut self) -> crate::FieldWriter<'_, PIN_CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, PIN_CTRL_SPEC, 4>>::new(self, 8)
    }
    #[doc = "Bits 12:14 - IO pin power switch delay, delay unit is one APB clock."]
    #[inline(always)]
    pub fn switch_prt_num(&mut self) -> crate::FieldWriter<'_, PIN_CTRL_SPEC, 3> {
        <crate::FieldWriter<'_, PIN_CTRL_SPEC, 3>>::new(self, 12)
    }
    #[doc = "Bit 15 - Select power voltage for GPIO33 ~ GPIO37. 1: select VDD_SPI 1.8 V. 0: select VDD3P3_CPU 3.3 V."]
    #[inline(always)]
    pub fn pad_power_ctrl(&mut self) -> crate::BitWriter<'_, PIN_CTRL_SPEC, PAD_POWER_CTRL> {
        <crate::BitWriter<'_, PIN_CTRL_SPEC, PAD_POWER_CTRL>>::new(self, 15)
    }
}
#[doc = "`PIN_CTRL` register"]
pub struct PIN_CTRL_SPEC;
unsafe impl crate::RegisterSpec for PIN_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x27ff;
}
