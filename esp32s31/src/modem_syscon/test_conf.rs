#[doc = "Register `TEST_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TEST_CONF` writer"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn modem_ant_force_sel_bt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn modem_ant_force_sel_wifi(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn fpga_debug_clkswitch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn fpga_debug_clk80(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn fpga_debug_clk40(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn fpga_debug_clk20(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn fpga_debug_clk10(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn modem_mem_mode_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn modem_dis_wifi6_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, TEST_CONF_SPEC> {
        <crate::BitWriter<'_, TEST_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn modem_ant_force_sel_bt(&mut self) -> crate::BitWriter<'_, TEST_CONF_SPEC> {
        <crate::BitWriter<'_, TEST_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn modem_ant_force_sel_wifi(&mut self) -> crate::BitWriter<'_, TEST_CONF_SPEC> {
        <crate::BitWriter<'_, TEST_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn fpga_debug_clkswitch(&mut self) -> crate::BitWriter<'_, TEST_CONF_SPEC> {
        <crate::BitWriter<'_, TEST_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn fpga_debug_clk80(&mut self) -> crate::BitWriter<'_, TEST_CONF_SPEC> {
        <crate::BitWriter<'_, TEST_CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn fpga_debug_clk40(&mut self) -> crate::BitWriter<'_, TEST_CONF_SPEC> {
        <crate::BitWriter<'_, TEST_CONF_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn fpga_debug_clk20(&mut self) -> crate::BitWriter<'_, TEST_CONF_SPEC> {
        <crate::BitWriter<'_, TEST_CONF_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn fpga_debug_clk10(&mut self) -> crate::BitWriter<'_, TEST_CONF_SPEC> {
        <crate::BitWriter<'_, TEST_CONF_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn modem_mem_mode_force(&mut self) -> crate::BitWriter<'_, TEST_CONF_SPEC> {
        <crate::BitWriter<'_, TEST_CONF_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn modem_dis_wifi6_force(&mut self) -> crate::BitWriter<'_, TEST_CONF_SPEC> {
        <crate::BitWriter<'_, TEST_CONF_SPEC>>::new(self, 9)
    }
}
#[doc = "`TEST_CONF` register"]
pub struct TEST_CONF_SPEC;
unsafe impl crate::RegisterSpec for TEST_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0100;
}
