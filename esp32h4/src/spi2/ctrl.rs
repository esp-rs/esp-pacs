#[doc = "Register `CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CTRL` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the bit order in read-data (MISO) state. \\\\ 0: MSB first \\\\ 1: LSB first \\\\ Can be configured in CONF state.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BIT_ORDER {
    #[doc = "0: MSB first (normal 1/2/4-bit order)."]
    MsbFirst        = 0,
    #[doc = "1: LSB first (reversed 1/2/4-bit order)."]
    LsbFirst        = 1,
    #[doc = "2: MSB first with swapped bit-lane order in 2/4-bit modes."]
    MsbFirstSwapped = 2,
    #[doc = "3: LSB first with swapped bit-lane order in 2/4-bit modes."]
    LsbFirstSwapped = 3,
}
impl From<BIT_ORDER> for u8 {
    #[inline(always)]
    fn from(variant: BIT_ORDER) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for BIT_ORDER {
    type Ux = u8;
}
impl crate::IsEnum for BIT_ORDER {}
impl crate::FieldReader<BIT_ORDER> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> BIT_ORDER {
        match self.bits {
            0 => BIT_ORDER::MsbFirst,
            1 => BIT_ORDER::LsbFirst,
            2 => BIT_ORDER::MsbFirstSwapped,
            3 => BIT_ORDER::LsbFirstSwapped,
            _ => unreachable!(),
        }
    }
    #[doc = "MSB first (normal 1/2/4-bit order)."]
    #[inline(always)]
    pub fn is_msb_first(&self) -> bool {
        *self == BIT_ORDER::MsbFirst
    }
    #[doc = "LSB first (reversed 1/2/4-bit order)."]
    #[inline(always)]
    pub fn is_lsb_first(&self) -> bool {
        *self == BIT_ORDER::LsbFirst
    }
    #[doc = "MSB first with swapped bit-lane order in 2/4-bit modes."]
    #[inline(always)]
    pub fn is_msb_first_swapped(&self) -> bool {
        *self == BIT_ORDER::MsbFirstSwapped
    }
    #[doc = "LSB first with swapped bit-lane order in 2/4-bit modes."]
    #[inline(always)]
    pub fn is_lsb_first_swapped(&self) -> bool {
        *self == BIT_ORDER::LsbFirstSwapped
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, BIT_ORDER, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "MSB first (normal 1/2/4-bit order)."]
    #[inline(always)]
    pub fn msb_first(self) -> &'a mut REG::W {
        self.variant(BIT_ORDER::MsbFirst)
    }
    #[doc = "LSB first (reversed 1/2/4-bit order)."]
    #[inline(always)]
    pub fn lsb_first(self) -> &'a mut REG::W {
        self.variant(BIT_ORDER::LsbFirst)
    }
    #[doc = "MSB first with swapped bit-lane order in 2/4-bit modes."]
    #[inline(always)]
    pub fn msb_first_swapped(self) -> &'a mut REG::W {
        self.variant(BIT_ORDER::MsbFirstSwapped)
    }
    #[doc = "LSB first with swapped bit-lane order in 2/4-bit modes."]
    #[inline(always)]
    pub fn lsb_first_swapped(self) -> &'a mut REG::W {
        self.variant(BIT_ORDER::LsbFirstSwapped)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 3 - Configures whether or not to output the FSPI bus signals in DUMMY state. \\\\ 0: Not output \\\\ 1: Output \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn dummy_out(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 5 - Configures whether or not to enable 2-bit mode during address (ADDR) state.\\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn faddr_dual(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Configures whether or not to enable 4-bit mode during address (ADDR) state. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn faddr_quad(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Configures whether or not to enable 8-bit mode during address (ADDR) state. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn faddr_oct(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Configures whether or not to enable 2-bit mode during command (CMD) state. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn fcmd_dual(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Configures whether or not to enable 4-bit mode during command (CMD) state. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn fcmd_quad(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Configures whether or not to enable 8-bit mode during command (CMD) state. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn fcmd_oct(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 14 - Configures whether or not to enable the 2-bit mode of read-data (DIN) state in read operations. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn fread_dual(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Configures whether or not to enable the 4-bit mode of read-data (DIN) state in read operations. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn fread_quad(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Configures whether or not to enable the 8-bit mode of read-data (DIN) state in read operations. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn fread_oct(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 18 - Configures MISO line polarity. \\\\ 0: Low \\\\ 1: High \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn q_pol(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Configures MOSI line polarity. \\\\ 0: Low \\\\ 1: High \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn d_pol(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Configures SPI_HOLD output value when SPI is in idle. \\\\ 0: Output low \\\\ 1: Output high \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn hold_pol(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Configures the output value of write-protect signal when SPI is in idle. \\\\ 0: Output low \\\\ 1: Output high \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn wp_pol(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bits 23:24 - Configures the bit order in read-data (MISO) state. \\\\ 0: MSB first \\\\ 1: LSB first \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn rd_bit_order(&self) -> crate::FieldReader<BIT_ORDER> {
        <crate::FieldReader<BIT_ORDER>>::new(((self.bits >> 23) & 3) as u8)
    }
    #[doc = "Bits 25:26 - Configures the bit order in command (CMD), address (ADDR), and write-data (MOSI) states. \\\\ 0: MSB first \\\\ 1: LSB first \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn wr_bit_order(&self) -> crate::FieldReader<BIT_ORDER> {
        <crate::FieldReader<BIT_ORDER>>::new(((self.bits >> 25) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 3 - Configures whether or not to output the FSPI bus signals in DUMMY state. \\\\ 0: Not output \\\\ 1: Output \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn dummy_out(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 5 - Configures whether or not to enable 2-bit mode during address (ADDR) state.\\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn faddr_dual(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures whether or not to enable 4-bit mode during address (ADDR) state. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn faddr_quad(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 8 - Configures whether or not to enable 2-bit mode during command (CMD) state. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn fcmd_dual(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configures whether or not to enable 4-bit mode during command (CMD) state. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn fcmd_quad(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 14 - Configures whether or not to enable the 2-bit mode of read-data (DIN) state in read operations. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn fread_dual(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Configures whether or not to enable the 4-bit mode of read-data (DIN) state in read operations. \\\\ 0: Disable \\\\ 1: Enable \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn fread_quad(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 18 - Configures MISO line polarity. \\\\ 0: Low \\\\ 1: High \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn q_pol(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Configures MOSI line polarity. \\\\ 0: Low \\\\ 1: High \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn d_pol(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Configures SPI_HOLD output value when SPI is in idle. \\\\ 0: Output low \\\\ 1: Output high \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn hold_pol(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Configures the output value of write-protect signal when SPI is in idle. \\\\ 0: Output low \\\\ 1: Output high \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn wp_pol(&mut self) -> crate::BitWriter<'_, CTRL_SPEC> {
        <crate::BitWriter<'_, CTRL_SPEC>>::new(self, 21)
    }
    #[doc = "Bits 23:24 - Configures the bit order in read-data (MISO) state. \\\\ 0: MSB first \\\\ 1: LSB first \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn rd_bit_order(&mut self) -> crate::FieldWriter<'_, CTRL_SPEC, 2, BIT_ORDER, crate::Safe> {
        <crate::FieldWriter<'_, CTRL_SPEC, 2, BIT_ORDER, crate::Safe>>::new(self, 23)
    }
    #[doc = "Bits 25:26 - Configures the bit order in command (CMD), address (ADDR), and write-data (MOSI) states. \\\\ 0: MSB first \\\\ 1: LSB first \\\\ Can be configured in CONF state."]
    #[inline(always)]
    pub fn wr_bit_order(&mut self) -> crate::FieldWriter<'_, CTRL_SPEC, 2, BIT_ORDER, crate::Safe> {
        <crate::FieldWriter<'_, CTRL_SPEC, 2, BIT_ORDER, crate::Safe>>::new(self, 25)
    }
}
#[doc = "`CTRL` register"]
pub struct CTRL_SPEC;
unsafe impl crate::RegisterSpec for CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x003c_0000;
}
