#[doc = "Register `LCD_USER` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LCD_USER` writer"]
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
    #[doc = "Bits 0:12 - Configure the cycles for DOUT phase of LCD module. The cycles = this value + 1."]
    #[inline(always)]
    pub fn lcd_dout_cyclelen(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x1fff) as u16)
    }
    #[doc = "Bit 13 - LCD continues outputting data when LCD is in DOUT phase, till LCD_CAM_LCD_START is cleared or LCD_CAM_LCD_RESET is set."]
    #[inline(always)]
    pub fn lcd_always_out_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 19 - 1: Swap every two data bytes, valid in 8-bit mode. 0: Do not swap."]
    #[inline(always)]
    pub fn lcd_8bits_order(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - 1: Update LCD registers. This bit is cleared by hardware. 0: Do not care."]
    #[inline(always)]
    pub fn lcd_update(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - 1: Change data bit order. Change LCD_DATA_out\\[7:0\\] to LCD_DATA_out\\[0:7\\] in 8-bit mode, and bits\\[15:0\\] to bits\\[0:15\\] in 16-bit mode. 0: Do not change."]
    #[inline(always)]
    pub fn lcd_bit_order(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - 1: Invert data byte order, only valid in 16-bit mode. 0: Do not invert."]
    #[inline(always)]
    pub fn lcd_byte_order(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - 1: The width of output LCD data is 16 bits. 0: The width of output LCD data is 8 bits."]
    #[inline(always)]
    pub fn lcd_2byte_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - 1: Be able to send data out in LCD sequence when LCD starts. 0: Disable."]
    #[inline(always)]
    pub fn lcd_dout(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - 1: Enable DUMMY phase in LCD sequence when LCD starts. 0: Disable."]
    #[inline(always)]
    pub fn lcd_dummy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - 1: Be able to send command in LCD sequence when LCD starts. 0: Disable."]
    #[inline(always)]
    pub fn lcd_cmd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - LCD starts sending data enable signal, valid in high level."]
    #[inline(always)]
    pub fn lcd_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bits 29:30 - Configure DUMMY cycles. DUMMY cycles = this value + 1."]
    #[inline(always)]
    pub fn lcd_dummy_cyclelen(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 3) as u8)
    }
    #[doc = "Bit 31 - The cycle length of command phase. 1: 2 cycles. 0: 1 cycle."]
    #[inline(always)]
    pub fn lcd_cmd_2_cycle_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:12 - Configure the cycles for DOUT phase of LCD module. The cycles = this value + 1."]
    #[inline(always)]
    pub fn lcd_dout_cyclelen(&mut self) -> crate::FieldWriter<'_, LCD_USER_SPEC, 13, u16> {
        <crate::FieldWriter<'_, LCD_USER_SPEC, 13, u16>>::new(self, 0)
    }
    #[doc = "Bit 13 - LCD continues outputting data when LCD is in DOUT phase, till LCD_CAM_LCD_START is cleared or LCD_CAM_LCD_RESET is set."]
    #[inline(always)]
    pub fn lcd_always_out_en(&mut self) -> crate::BitWriter<'_, LCD_USER_SPEC> {
        <crate::BitWriter<'_, LCD_USER_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 19 - 1: Swap every two data bytes, valid in 8-bit mode. 0: Do not swap."]
    #[inline(always)]
    pub fn lcd_8bits_order(&mut self) -> crate::BitWriter<'_, LCD_USER_SPEC> {
        <crate::BitWriter<'_, LCD_USER_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - 1: Update LCD registers. This bit is cleared by hardware. 0: Do not care."]
    #[inline(always)]
    pub fn lcd_update(&mut self) -> crate::BitWriter<'_, LCD_USER_SPEC> {
        <crate::BitWriter<'_, LCD_USER_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - 1: Change data bit order. Change LCD_DATA_out\\[7:0\\] to LCD_DATA_out\\[0:7\\] in 8-bit mode, and bits\\[15:0\\] to bits\\[0:15\\] in 16-bit mode. 0: Do not change."]
    #[inline(always)]
    pub fn lcd_bit_order(&mut self) -> crate::BitWriter<'_, LCD_USER_SPEC> {
        <crate::BitWriter<'_, LCD_USER_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - 1: Invert data byte order, only valid in 16-bit mode. 0: Do not invert."]
    #[inline(always)]
    pub fn lcd_byte_order(&mut self) -> crate::BitWriter<'_, LCD_USER_SPEC> {
        <crate::BitWriter<'_, LCD_USER_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - 1: The width of output LCD data is 16 bits. 0: The width of output LCD data is 8 bits."]
    #[inline(always)]
    pub fn lcd_2byte_en(&mut self) -> crate::BitWriter<'_, LCD_USER_SPEC> {
        <crate::BitWriter<'_, LCD_USER_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - 1: Be able to send data out in LCD sequence when LCD starts. 0: Disable."]
    #[inline(always)]
    pub fn lcd_dout(&mut self) -> crate::BitWriter<'_, LCD_USER_SPEC> {
        <crate::BitWriter<'_, LCD_USER_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - 1: Enable DUMMY phase in LCD sequence when LCD starts. 0: Disable."]
    #[inline(always)]
    pub fn lcd_dummy(&mut self) -> crate::BitWriter<'_, LCD_USER_SPEC> {
        <crate::BitWriter<'_, LCD_USER_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - 1: Be able to send command in LCD sequence when LCD starts. 0: Disable."]
    #[inline(always)]
    pub fn lcd_cmd(&mut self) -> crate::BitWriter<'_, LCD_USER_SPEC> {
        <crate::BitWriter<'_, LCD_USER_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - LCD starts sending data enable signal, valid in high level."]
    #[inline(always)]
    pub fn lcd_start(&mut self) -> crate::BitWriter<'_, LCD_USER_SPEC> {
        <crate::BitWriter<'_, LCD_USER_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Reset LCD module."]
    #[inline(always)]
    pub fn lcd_reset(&mut self) -> crate::BitWriter<'_, LCD_USER_SPEC> {
        <crate::BitWriter<'_, LCD_USER_SPEC>>::new(self, 28)
    }
    #[doc = "Bits 29:30 - Configure DUMMY cycles. DUMMY cycles = this value + 1."]
    #[inline(always)]
    pub fn lcd_dummy_cyclelen(&mut self) -> crate::FieldWriter<'_, LCD_USER_SPEC, 2> {
        <crate::FieldWriter<'_, LCD_USER_SPEC, 2>>::new(self, 29)
    }
    #[doc = "Bit 31 - The cycle length of command phase. 1: 2 cycles. 0: 1 cycle."]
    #[inline(always)]
    pub fn lcd_cmd_2_cycle_en(&mut self) -> crate::BitWriter<'_, LCD_USER_SPEC> {
        <crate::BitWriter<'_, LCD_USER_SPEC>>::new(self, 31)
    }
}
#[doc = "`LCD_USER` register"]
pub struct LCD_USER_SPEC;
unsafe impl crate::RegisterSpec for LCD_USER_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
