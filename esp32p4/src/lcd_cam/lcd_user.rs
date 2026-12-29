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
#[doc = "0: ABAB->BABA. 1: ABC->ACB. 2: ABC->BAC. 3: ABC->BCA. 4:ABC->CAB. 5:ABC->CBA\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BYTE_SWIZZLE_MODE {
    #[doc = "0: Swap adjacent bytes (AB -> BA)."]
    Ab2ba   = 0,
    #[doc = "1: Swizzle 3 bytes: ABC -> ACB."]
    Abc2acb = 1,
    #[doc = "2: Swizzle 3 bytes: ABC -> BAC."]
    Abc2bac = 2,
    #[doc = "3: Swizzle 3 bytes: ABC -> BCA."]
    Abc2bca = 3,
    #[doc = "4: Swizzle 3 bytes: ABC -> CAB."]
    Abc2cab = 4,
    #[doc = "5: Swizzle 3 bytes: ABC -> CBA."]
    Abc2cba = 5,
}
impl From<BYTE_SWIZZLE_MODE> for u8 {
    #[inline(always)]
    fn from(variant: BYTE_SWIZZLE_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for BYTE_SWIZZLE_MODE {
    type Ux = u8;
}
impl crate::IsEnum for BYTE_SWIZZLE_MODE {}
impl crate::FieldReader<BYTE_SWIZZLE_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<BYTE_SWIZZLE_MODE> {
        match self.bits {
            0 => Some(BYTE_SWIZZLE_MODE::Ab2ba),
            1 => Some(BYTE_SWIZZLE_MODE::Abc2acb),
            2 => Some(BYTE_SWIZZLE_MODE::Abc2bac),
            3 => Some(BYTE_SWIZZLE_MODE::Abc2bca),
            4 => Some(BYTE_SWIZZLE_MODE::Abc2cab),
            5 => Some(BYTE_SWIZZLE_MODE::Abc2cba),
            _ => None,
        }
    }
    #[doc = "Swap adjacent bytes (AB -> BA)."]
    #[inline(always)]
    pub fn is_ab2ba(&self) -> bool {
        *self == BYTE_SWIZZLE_MODE::Ab2ba
    }
    #[doc = "Swizzle 3 bytes: ABC -> ACB."]
    #[inline(always)]
    pub fn is_abc2acb(&self) -> bool {
        *self == BYTE_SWIZZLE_MODE::Abc2acb
    }
    #[doc = "Swizzle 3 bytes: ABC -> BAC."]
    #[inline(always)]
    pub fn is_abc2bac(&self) -> bool {
        *self == BYTE_SWIZZLE_MODE::Abc2bac
    }
    #[doc = "Swizzle 3 bytes: ABC -> BCA."]
    #[inline(always)]
    pub fn is_abc2bca(&self) -> bool {
        *self == BYTE_SWIZZLE_MODE::Abc2bca
    }
    #[doc = "Swizzle 3 bytes: ABC -> CAB."]
    #[inline(always)]
    pub fn is_abc2cab(&self) -> bool {
        *self == BYTE_SWIZZLE_MODE::Abc2cab
    }
    #[doc = "Swizzle 3 bytes: ABC -> CBA."]
    #[inline(always)]
    pub fn is_abc2cba(&self) -> bool {
        *self == BYTE_SWIZZLE_MODE::Abc2cba
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, BYTE_SWIZZLE_MODE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Swap adjacent bytes (AB -> BA)."]
    #[inline(always)]
    pub fn ab2ba(self) -> &'a mut REG::W {
        self.variant(BYTE_SWIZZLE_MODE::Ab2ba)
    }
    #[doc = "Swizzle 3 bytes: ABC -> ACB."]
    #[inline(always)]
    pub fn abc2acb(self) -> &'a mut REG::W {
        self.variant(BYTE_SWIZZLE_MODE::Abc2acb)
    }
    #[doc = "Swizzle 3 bytes: ABC -> BAC."]
    #[inline(always)]
    pub fn abc2bac(self) -> &'a mut REG::W {
        self.variant(BYTE_SWIZZLE_MODE::Abc2bac)
    }
    #[doc = "Swizzle 3 bytes: ABC -> BCA."]
    #[inline(always)]
    pub fn abc2bca(self) -> &'a mut REG::W {
        self.variant(BYTE_SWIZZLE_MODE::Abc2bca)
    }
    #[doc = "Swizzle 3 bytes: ABC -> CAB."]
    #[inline(always)]
    pub fn abc2cab(self) -> &'a mut REG::W {
        self.variant(BYTE_SWIZZLE_MODE::Abc2cab)
    }
    #[doc = "Swizzle 3 bytes: ABC -> CBA."]
    #[inline(always)]
    pub fn abc2cba(self) -> &'a mut REG::W {
        self.variant(BYTE_SWIZZLE_MODE::Abc2cba)
    }
}
#[doc = "2: 24bit mode. 1: 16bit mode. 0: 8bit mode\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BUS_WIDTH {
    #[doc = "0: 8-bit data width."]
    Bits8  = 0,
    #[doc = "1: 16-bit data width."]
    Bits16 = 1,
    #[doc = "2: 24-bit data width."]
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
    #[doc = "8-bit data width."]
    #[inline(always)]
    pub fn is_bits8(&self) -> bool {
        *self == BUS_WIDTH::Bits8
    }
    #[doc = "16-bit data width."]
    #[inline(always)]
    pub fn is_bits16(&self) -> bool {
        *self == BUS_WIDTH::Bits16
    }
    #[doc = "24-bit data width."]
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
    #[doc = "8-bit data width."]
    #[inline(always)]
    pub fn bits8(self) -> &'a mut REG::W {
        self.variant(BUS_WIDTH::Bits8)
    }
    #[doc = "16-bit data width."]
    #[inline(always)]
    pub fn bits16(self) -> &'a mut REG::W {
        self.variant(BUS_WIDTH::Bits16)
    }
    #[doc = "24-bit data width."]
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
    #[doc = "Bits 0:12 - The output data cycles minus 1 of LCD module."]
    #[inline(always)]
    pub fn lcd_dout_cyclelen(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x1fff) as u16)
    }
    #[doc = "Bit 13 - LCD always output when LCD is in LCD_DOUT state, unless reg_lcd_start is cleared or reg_lcd_reset is set."]
    #[inline(always)]
    pub fn lcd_always_out_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bits 14:16 - 0: ABAB->BABA. 1: ABC->ACB. 2: ABC->BAC. 3: ABC->BCA. 4:ABC->CAB. 5:ABC->CBA"]
    #[inline(always)]
    pub fn lcd_dout_byte_swizzle_mode(&self) -> crate::FieldReader<BYTE_SWIZZLE_MODE> {
        <crate::FieldReader<BYTE_SWIZZLE_MODE>>::new(((self.bits >> 14) & 7) as u8)
    }
    #[doc = "Bit 17 - 1: enable byte swizzle 0: disable"]
    #[inline(always)]
    pub fn lcd_dout_byte_swizzle_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - 1: change bit order in every byte. 0: Not change."]
    #[inline(always)]
    pub fn lcd_dout_bit_order(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bits 19:20 - 2: 24bit mode. 1: 16bit mode. 0: 8bit mode"]
    #[inline(always)]
    pub fn lcd_byte_mode(&self) -> crate::FieldReader<BUS_WIDTH> {
        <crate::FieldReader<BUS_WIDTH>>::new(((self.bits >> 19) & 3) as u8)
    }
    #[doc = "Bit 21 - 1: Update LCD registers, will be cleared by hardware. 0 : Not care."]
    #[inline(always)]
    pub fn lcd_update(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - 1: Change data bit order, change LCD_DATA_out\\[7:0\\] to LCD_DATA_out\\[0:7\\] in one byte mode, and bits\\[15:0\\] to bits\\[0:15\\] in two byte mode. 0: Not change."]
    #[inline(always)]
    pub fn lcd_bit_order(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - 1: invert data byte order, only valid in 2 byte mode. 0: Not change."]
    #[inline(always)]
    pub fn lcd_byte_order(&self) -> crate::BitReader {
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
    #[doc = "Bit 27 - LCD start sending data enable signal, valid in high level."]
    #[inline(always)]
    pub fn lcd_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bits 29:30 - The dummy cycle length minus 1."]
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
    #[doc = "Bits 0:12 - The output data cycles minus 1 of LCD module."]
    #[inline(always)]
    pub fn lcd_dout_cyclelen(&mut self) -> crate::FieldWriter<'_, LCD_USER_SPEC, 13, u16> {
        <crate::FieldWriter<'_, LCD_USER_SPEC, 13, u16>>::new(self, 0)
    }
    #[doc = "Bit 13 - LCD always output when LCD is in LCD_DOUT state, unless reg_lcd_start is cleared or reg_lcd_reset is set."]
    #[inline(always)]
    pub fn lcd_always_out_en(&mut self) -> crate::BitWriter<'_, LCD_USER_SPEC> {
        <crate::BitWriter<'_, LCD_USER_SPEC>>::new(self, 13)
    }
    #[doc = "Bits 14:16 - 0: ABAB->BABA. 1: ABC->ACB. 2: ABC->BAC. 3: ABC->BCA. 4:ABC->CAB. 5:ABC->CBA"]
    #[inline(always)]
    pub fn lcd_dout_byte_swizzle_mode(
        &mut self,
    ) -> crate::FieldWriter<'_, LCD_USER_SPEC, 3, BYTE_SWIZZLE_MODE> {
        <crate::FieldWriter<'_, LCD_USER_SPEC, 3, BYTE_SWIZZLE_MODE>>::new(self, 14)
    }
    #[doc = "Bit 17 - 1: enable byte swizzle 0: disable"]
    #[inline(always)]
    pub fn lcd_dout_byte_swizzle_enable(&mut self) -> crate::BitWriter<'_, LCD_USER_SPEC> {
        <crate::BitWriter<'_, LCD_USER_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - 1: change bit order in every byte. 0: Not change."]
    #[inline(always)]
    pub fn lcd_dout_bit_order(&mut self) -> crate::BitWriter<'_, LCD_USER_SPEC> {
        <crate::BitWriter<'_, LCD_USER_SPEC>>::new(self, 18)
    }
    #[doc = "Bits 19:20 - 2: 24bit mode. 1: 16bit mode. 0: 8bit mode"]
    #[inline(always)]
    pub fn lcd_byte_mode(&mut self) -> crate::FieldWriter<'_, LCD_USER_SPEC, 2, BUS_WIDTH> {
        <crate::FieldWriter<'_, LCD_USER_SPEC, 2, BUS_WIDTH>>::new(self, 19)
    }
    #[doc = "Bit 21 - 1: Update LCD registers, will be cleared by hardware. 0 : Not care."]
    #[inline(always)]
    pub fn lcd_update(&mut self) -> crate::BitWriter<'_, LCD_USER_SPEC> {
        <crate::BitWriter<'_, LCD_USER_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - 1: Change data bit order, change LCD_DATA_out\\[7:0\\] to LCD_DATA_out\\[0:7\\] in one byte mode, and bits\\[15:0\\] to bits\\[0:15\\] in two byte mode. 0: Not change."]
    #[inline(always)]
    pub fn lcd_bit_order(&mut self) -> crate::BitWriter<'_, LCD_USER_SPEC> {
        <crate::BitWriter<'_, LCD_USER_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - 1: invert data byte order, only valid in 2 byte mode. 0: Not change."]
    #[inline(always)]
    pub fn lcd_byte_order(&mut self) -> crate::BitWriter<'_, LCD_USER_SPEC> {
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
    #[doc = "Bit 27 - LCD start sending data enable signal, valid in high level."]
    #[inline(always)]
    pub fn lcd_start(&mut self) -> crate::BitWriter<'_, LCD_USER_SPEC> {
        <crate::BitWriter<'_, LCD_USER_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - The value of command."]
    #[inline(always)]
    pub fn lcd_reset(&mut self) -> crate::BitWriter<'_, LCD_USER_SPEC> {
        <crate::BitWriter<'_, LCD_USER_SPEC>>::new(self, 28)
    }
    #[doc = "Bits 29:30 - The dummy cycle length minus 1."]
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
    const RESET_VALUE: u32 = 0x01;
}
