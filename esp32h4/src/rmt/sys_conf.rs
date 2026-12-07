#[doc = "Register `SYS_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SYS_CONF` writer"]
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
    #[doc = "Bit 0 - Configures the memory access mode. \\\\ 0: Access memory by FIFO\\\\ 1: Access memory directly\\\\"]
    #[inline(always)]
    pub fn apb_fifo_mask(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether to enable the clock for RMT memory. \\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn mem_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set this bit to power down RMT memory."]
    #[inline(always)]
    pub fn mem_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - 1: Disable RMT memory light sleep power down function. 0: Power down RMT memory when RMT is in light sleep mode."]
    #[inline(always)]
    pub fn mem_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:11 - the integral part of the fractional divisor"]
    #[inline(always)]
    pub fn sclk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0xff) as u8)
    }
    #[doc = "Bits 12:17 - the numerator of the fractional part of the fractional divisor"]
    #[inline(always)]
    pub fn sclk_div_a(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x3f) as u8)
    }
    #[doc = "Bits 18:23 - the denominator of the fractional part of the fractional divisor"]
    #[inline(always)]
    pub fn sclk_div_b(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x3f) as u8)
    }
    #[doc = "Bits 24:25 - choose the clock source of rmt_sclk. 1:CLK_80Mhz,2:CLK_FOSC, 3:XTAL"]
    #[inline(always)]
    pub fn sclk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bit 26 - rmt_sclk switch"]
    #[inline(always)]
    pub fn sclk_active(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 31 - Configures whether to enable signal of RMT register clock gate. \\\\ 0: Power down the drive clock of registers\\\\ 1: Power up the drive clock of registers\\\\"]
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
    #[doc = "Bit 0 - Configures the memory access mode. \\\\ 0: Access memory by FIFO\\\\ 1: Access memory directly\\\\"]
    #[inline(always)]
    pub fn apb_fifo_mask(&mut self) -> crate::BitWriter<'_, SYS_CONF_SPEC> {
        <crate::BitWriter<'_, SYS_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether to enable the clock for RMT memory. \\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn mem_clk_force_on(&mut self) -> crate::BitWriter<'_, SYS_CONF_SPEC> {
        <crate::BitWriter<'_, SYS_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to power down RMT memory."]
    #[inline(always)]
    pub fn mem_force_pd(&mut self) -> crate::BitWriter<'_, SYS_CONF_SPEC> {
        <crate::BitWriter<'_, SYS_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - 1: Disable RMT memory light sleep power down function. 0: Power down RMT memory when RMT is in light sleep mode."]
    #[inline(always)]
    pub fn mem_force_pu(&mut self) -> crate::BitWriter<'_, SYS_CONF_SPEC> {
        <crate::BitWriter<'_, SYS_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:11 - the integral part of the fractional divisor"]
    #[inline(always)]
    pub fn sclk_div_num(&mut self) -> crate::FieldWriter<'_, SYS_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, SYS_CONF_SPEC, 8>>::new(self, 4)
    }
    #[doc = "Bits 12:17 - the numerator of the fractional part of the fractional divisor"]
    #[inline(always)]
    pub fn sclk_div_a(&mut self) -> crate::FieldWriter<'_, SYS_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, SYS_CONF_SPEC, 6>>::new(self, 12)
    }
    #[doc = "Bits 18:23 - the denominator of the fractional part of the fractional divisor"]
    #[inline(always)]
    pub fn sclk_div_b(&mut self) -> crate::FieldWriter<'_, SYS_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, SYS_CONF_SPEC, 6>>::new(self, 18)
    }
    #[doc = "Bits 24:25 - choose the clock source of rmt_sclk. 1:CLK_80Mhz,2:CLK_FOSC, 3:XTAL"]
    #[inline(always)]
    pub fn sclk_sel(&mut self) -> crate::FieldWriter<'_, SYS_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, SYS_CONF_SPEC, 2>>::new(self, 24)
    }
    #[doc = "Bit 26 - rmt_sclk switch"]
    #[inline(always)]
    pub fn sclk_active(&mut self) -> crate::BitWriter<'_, SYS_CONF_SPEC> {
        <crate::BitWriter<'_, SYS_CONF_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 31 - Configures whether to enable signal of RMT register clock gate. \\\\ 0: Power down the drive clock of registers\\\\ 1: Power up the drive clock of registers\\\\"]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, SYS_CONF_SPEC> {
        <crate::BitWriter<'_, SYS_CONF_SPEC>>::new(self, 31)
    }
}
#[doc = "`SYS_CONF` register"]
pub struct SYS_CONF_SPEC;
unsafe impl crate::RegisterSpec for SYS_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0500_0010;
}
