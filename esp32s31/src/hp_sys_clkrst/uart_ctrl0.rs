#[doc = "Register `UART_CTRL0%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `UART_CTRL0%s` writer"]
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
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn sys_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn apb_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn core_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn apb_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - need_des"]
    #[inline(always)]
    pub fn force_norst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:6 - need_des"]
    #[inline(always)]
    pub fn clk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 3) as u8)
    }
    #[doc = "Bit 7 - need_des"]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:15 - need_des"]
    #[inline(always)]
    pub fn sclk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - need_des"]
    #[inline(always)]
    pub fn sclk_div_numerator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - need_des"]
    #[inline(always)]
    pub fn sclk_div_denominator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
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
    pub fn sys_clk_en(&mut self) -> crate::BitWriter<'_, UART_CTRL0_SPEC> {
        <crate::BitWriter<'_, UART_CTRL0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn apb_clk_en(&mut self) -> crate::BitWriter<'_, UART_CTRL0_SPEC> {
        <crate::BitWriter<'_, UART_CTRL0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn core_rst_en(&mut self) -> crate::BitWriter<'_, UART_CTRL0_SPEC> {
        <crate::BitWriter<'_, UART_CTRL0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn apb_rst_en(&mut self) -> crate::BitWriter<'_, UART_CTRL0_SPEC> {
        <crate::BitWriter<'_, UART_CTRL0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - need_des"]
    #[inline(always)]
    pub fn force_norst(&mut self) -> crate::BitWriter<'_, UART_CTRL0_SPEC> {
        <crate::BitWriter<'_, UART_CTRL0_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 5:6 - need_des"]
    #[inline(always)]
    pub fn clk_src_sel(&mut self) -> crate::FieldWriter<'_, UART_CTRL0_SPEC, 2> {
        <crate::FieldWriter<'_, UART_CTRL0_SPEC, 2>>::new(self, 5)
    }
    #[doc = "Bit 7 - need_des"]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, UART_CTRL0_SPEC> {
        <crate::BitWriter<'_, UART_CTRL0_SPEC>>::new(self, 7)
    }
    #[doc = "Bits 8:15 - need_des"]
    #[inline(always)]
    pub fn sclk_div_num(&mut self) -> crate::FieldWriter<'_, UART_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, UART_CTRL0_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - need_des"]
    #[inline(always)]
    pub fn sclk_div_numerator(&mut self) -> crate::FieldWriter<'_, UART_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, UART_CTRL0_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31 - need_des"]
    #[inline(always)]
    pub fn sclk_div_denominator(&mut self) -> crate::FieldWriter<'_, UART_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, UART_CTRL0_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`UART_CTRL0%s` register"]
pub struct UART_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for UART_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x83;
}
