#[doc = "Register `LCD_MISC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LCD_MISC` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "The wire width of LCD output. 0: 8bit. 1: 16bit 2: 24bit\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BUS_WIDTH {
    #[doc = "0: 8-bit GPIO output width."]
    Bits8  = 0,
    #[doc = "1: 16-bit GPIO output width."]
    Bits16 = 1,
    #[doc = "2: 24-bit GPIO output width."]
    Bits24 = 2,
}
impl From<BUS_WIDTH> for u8 {
    #[inline(always)]
    fn from(variant: BUS_WIDTH) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for BUS_WIDTH {
    type Ux = u8;
}
impl crate::IsEnum for BUS_WIDTH {}
impl crate::FieldReader<BUS_WIDTH> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<BUS_WIDTH> {
        match self.bits {
            0 => Some(BUS_WIDTH::Bits8),
            1 => Some(BUS_WIDTH::Bits16),
            2 => Some(BUS_WIDTH::Bits24),
            _ => None,
        }
    }
    #[doc = "8-bit GPIO output width."]
    #[inline(always)]
    pub fn is_bits8(&self) -> bool {
        *self == BUS_WIDTH::Bits8
    }
    #[doc = "16-bit GPIO output width."]
    #[inline(always)]
    pub fn is_bits16(&self) -> bool {
        *self == BUS_WIDTH::Bits16
    }
    #[doc = "24-bit GPIO output width."]
    #[inline(always)]
    pub fn is_bits24(&self) -> bool {
        *self == BUS_WIDTH::Bits24
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, BUS_WIDTH>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "8-bit GPIO output width."]
    #[inline(always)]
    pub fn bits8(self) -> &'a mut REG::W {
        self.variant(BUS_WIDTH::Bits8)
    }
    #[doc = "16-bit GPIO output width."]
    #[inline(always)]
    pub fn bits16(self) -> &'a mut REG::W {
        self.variant(BUS_WIDTH::Bits16)
    }
    #[doc = "24-bit GPIO output width."]
    #[inline(always)]
    pub fn bits24(self) -> &'a mut REG::W {
        self.variant(BUS_WIDTH::Bits24)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 3 - 1: Enable LCD RGB mode. 0: Disable LCD RGB mode."]
    #[inline(always)]
    pub fn lcd_rgb_mode_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:5 - The wire width of LCD output. 0: 8bit. 1: 16bit 2: 24bit"]
    #[inline(always)]
    pub fn lcd_wire_mode(&self) -> crate::FieldReader<BUS_WIDTH> {
        <crate::FieldReader<BUS_WIDTH>>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:11 - The setup cycle length minus 1 in LCD non-RGB mode."]
    #[inline(always)]
    pub fn lcd_vfk_cyclelen(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x3f) as u8)
    }
    #[doc = "Bits 12:24 - The vertical back blank region cycle length minus 1 in LCD RGB mode, or the hold time cycle length in LCD non-RGB mode."]
    #[inline(always)]
    pub fn lcd_vbk_cyclelen(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 12) & 0x1fff) as u16)
    }
    #[doc = "Bit 25 - 1: Send the next frame data when the current frame is sent out. 0: LCD stops when the current frame is sent out."]
    #[inline(always)]
    pub fn lcd_next_frame_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - 1: Enable blank region when LCD sends data out. 0: No blank region."]
    #[inline(always)]
    pub fn lcd_bk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28 - 1: LCD_CD = !reg_cd_idle_edge when lcd_st\\[2:0\\] is in LCD_DOUT state. 0: LCD_CD = reg_cd_idle_edge."]
    #[inline(always)]
    pub fn lcd_cd_data_set(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - 1: LCD_CD = !reg_cd_idle_edge when lcd_st\\[2:0\\] is in LCD_DUMMY state. 0: LCD_CD = reg_cd_idle_edge."]
    #[inline(always)]
    pub fn lcd_cd_dummy_set(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - 1: LCD_CD = !reg_cd_idle_edge when lcd_st\\[2:0\\] is in LCD_CMD state. 0: LCD_CD = reg_cd_idle_edge."]
    #[inline(always)]
    pub fn lcd_cd_cmd_set(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - The default value of LCD_CD."]
    #[inline(always)]
    pub fn lcd_cd_idle_edge(&self) -> crate::BitReader {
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
    #[doc = "Bit 3 - 1: Enable LCD RGB mode. 0: Disable LCD RGB mode."]
    #[inline(always)]
    pub fn lcd_rgb_mode_en(&mut self) -> crate::BitWriter<'_, LCD_MISC_SPEC> {
        <crate::BitWriter<'_, LCD_MISC_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:5 - The wire width of LCD output. 0: 8bit. 1: 16bit 2: 24bit"]
    #[inline(always)]
    pub fn lcd_wire_mode(&mut self) -> crate::FieldWriter<'_, LCD_MISC_SPEC, 2, BUS_WIDTH> {
        <crate::FieldWriter<'_, LCD_MISC_SPEC, 2, BUS_WIDTH>>::new(self, 4)
    }
    #[doc = "Bits 6:11 - The setup cycle length minus 1 in LCD non-RGB mode."]
    #[inline(always)]
    pub fn lcd_vfk_cyclelen(&mut self) -> crate::FieldWriter<'_, LCD_MISC_SPEC, 6> {
        <crate::FieldWriter<'_, LCD_MISC_SPEC, 6>>::new(self, 6)
    }
    #[doc = "Bits 12:24 - The vertical back blank region cycle length minus 1 in LCD RGB mode, or the hold time cycle length in LCD non-RGB mode."]
    #[inline(always)]
    pub fn lcd_vbk_cyclelen(&mut self) -> crate::FieldWriter<'_, LCD_MISC_SPEC, 13, u16> {
        <crate::FieldWriter<'_, LCD_MISC_SPEC, 13, u16>>::new(self, 12)
    }
    #[doc = "Bit 25 - 1: Send the next frame data when the current frame is sent out. 0: LCD stops when the current frame is sent out."]
    #[inline(always)]
    pub fn lcd_next_frame_en(&mut self) -> crate::BitWriter<'_, LCD_MISC_SPEC> {
        <crate::BitWriter<'_, LCD_MISC_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - 1: Enable blank region when LCD sends data out. 0: No blank region."]
    #[inline(always)]
    pub fn lcd_bk_en(&mut self) -> crate::BitWriter<'_, LCD_MISC_SPEC> {
        <crate::BitWriter<'_, LCD_MISC_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - LCD AFIFO reset signal."]
    #[inline(always)]
    pub fn lcd_afifo_reset(&mut self) -> crate::BitWriter<'_, LCD_MISC_SPEC> {
        <crate::BitWriter<'_, LCD_MISC_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - 1: LCD_CD = !reg_cd_idle_edge when lcd_st\\[2:0\\] is in LCD_DOUT state. 0: LCD_CD = reg_cd_idle_edge."]
    #[inline(always)]
    pub fn lcd_cd_data_set(&mut self) -> crate::BitWriter<'_, LCD_MISC_SPEC> {
        <crate::BitWriter<'_, LCD_MISC_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - 1: LCD_CD = !reg_cd_idle_edge when lcd_st\\[2:0\\] is in LCD_DUMMY state. 0: LCD_CD = reg_cd_idle_edge."]
    #[inline(always)]
    pub fn lcd_cd_dummy_set(&mut self) -> crate::BitWriter<'_, LCD_MISC_SPEC> {
        <crate::BitWriter<'_, LCD_MISC_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - 1: LCD_CD = !reg_cd_idle_edge when lcd_st\\[2:0\\] is in LCD_CMD state. 0: LCD_CD = reg_cd_idle_edge."]
    #[inline(always)]
    pub fn lcd_cd_cmd_set(&mut self) -> crate::BitWriter<'_, LCD_MISC_SPEC> {
        <crate::BitWriter<'_, LCD_MISC_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - The default value of LCD_CD."]
    #[inline(always)]
    pub fn lcd_cd_idle_edge(&mut self) -> crate::BitWriter<'_, LCD_MISC_SPEC> {
        <crate::BitWriter<'_, LCD_MISC_SPEC>>::new(self, 31)
    }
}
#[doc = "`LCD_MISC` register"]
pub struct LCD_MISC_SPEC;
unsafe impl crate::RegisterSpec for LCD_MISC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xc0;
}
