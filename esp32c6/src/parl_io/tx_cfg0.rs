#[doc = "Register `TX_CFG0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TX_CFG0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Write 0 to enable sampling data on the rising edge of tx clock. Write 0 to enable sampling data on the falling edge of tx clock.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TX_SMP_EDGE_SEL {
    #[doc = "0: Do not invert TX output clock."]
    Normal = 0,
    #[doc = "1: Invert TX output clock."]
    Invert = 1,
}
impl From<TX_SMP_EDGE_SEL> for bool {
    #[inline(always)]
    fn from(variant: TX_SMP_EDGE_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<TX_SMP_EDGE_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TX_SMP_EDGE_SEL {
        match self.bits {
            false => TX_SMP_EDGE_SEL::Normal,
            true => TX_SMP_EDGE_SEL::Invert,
        }
    }
    #[doc = "Do not invert TX output clock."]
    #[inline(always)]
    pub fn is_normal(&self) -> bool {
        *self == TX_SMP_EDGE_SEL::Normal
    }
    #[doc = "Invert TX output clock."]
    #[inline(always)]
    pub fn is_invert(&self) -> bool {
        *self == TX_SMP_EDGE_SEL::Invert
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, TX_SMP_EDGE_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Do not invert TX output clock."]
    #[inline(always)]
    pub fn normal(self) -> &'a mut REG::W {
        self.variant(TX_SMP_EDGE_SEL::Normal)
    }
    #[doc = "Invert TX output clock."]
    #[inline(always)]
    pub fn invert(self) -> &'a mut REG::W {
        self.variant(TX_SMP_EDGE_SEL::Invert)
    }
}
#[doc = "Tx data bus width selection. 100: bus width is 1 bit 011: bus width is 2 bits 010: bus width is 4 bits 001: bus width is 8 bits 000: bus width is 16 bits\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TX_BUS_WID_SEL {
    #[doc = "0: 16-bit data bus."]
    Bits16 = 0,
    #[doc = "1: 8-bit data bus."]
    Bits8  = 1,
    #[doc = "2: 4-bit data bus."]
    Bits4  = 2,
    #[doc = "3: 2-bit data bus."]
    Bits2  = 3,
    #[doc = "4: 1-bit data bus."]
    Bits1  = 4,
}
impl From<TX_BUS_WID_SEL> for u8 {
    #[inline(always)]
    fn from(variant: TX_BUS_WID_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TX_BUS_WID_SEL {
    type Ux = u8;
}
impl crate::IsEnum for TX_BUS_WID_SEL {}
impl crate::FieldReader<TX_BUS_WID_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<TX_BUS_WID_SEL> {
        match self.bits {
            0 => Some(TX_BUS_WID_SEL::Bits16),
            1 => Some(TX_BUS_WID_SEL::Bits8),
            2 => Some(TX_BUS_WID_SEL::Bits4),
            3 => Some(TX_BUS_WID_SEL::Bits2),
            4 => Some(TX_BUS_WID_SEL::Bits1),
            _ => None,
        }
    }
    #[doc = "16-bit data bus."]
    #[inline(always)]
    pub fn is_bits16(&self) -> bool {
        *self == TX_BUS_WID_SEL::Bits16
    }
    #[doc = "8-bit data bus."]
    #[inline(always)]
    pub fn is_bits8(&self) -> bool {
        *self == TX_BUS_WID_SEL::Bits8
    }
    #[doc = "4-bit data bus."]
    #[inline(always)]
    pub fn is_bits4(&self) -> bool {
        *self == TX_BUS_WID_SEL::Bits4
    }
    #[doc = "2-bit data bus."]
    #[inline(always)]
    pub fn is_bits2(&self) -> bool {
        *self == TX_BUS_WID_SEL::Bits2
    }
    #[doc = "1-bit data bus."]
    #[inline(always)]
    pub fn is_bits1(&self) -> bool {
        *self == TX_BUS_WID_SEL::Bits1
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, TX_BUS_WID_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "16-bit data bus."]
    #[inline(always)]
    pub fn bits16(self) -> &'a mut REG::W {
        self.variant(TX_BUS_WID_SEL::Bits16)
    }
    #[doc = "8-bit data bus."]
    #[inline(always)]
    pub fn bits8(self) -> &'a mut REG::W {
        self.variant(TX_BUS_WID_SEL::Bits8)
    }
    #[doc = "4-bit data bus."]
    #[inline(always)]
    pub fn bits4(self) -> &'a mut REG::W {
        self.variant(TX_BUS_WID_SEL::Bits4)
    }
    #[doc = "2-bit data bus."]
    #[inline(always)]
    pub fn bits2(self) -> &'a mut REG::W {
        self.variant(TX_BUS_WID_SEL::Bits2)
    }
    #[doc = "1-bit data bus."]
    #[inline(always)]
    pub fn bits1(self) -> &'a mut REG::W {
        self.variant(TX_BUS_WID_SEL::Bits1)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 2:17 - Configures tx sending data byte length."]
    #[inline(always)]
    pub fn tx_bytelen(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 2) & 0xffff) as u16)
    }
    #[doc = "Bit 18 - Write 1 to enable output tx clock gating."]
    #[inline(always)]
    pub fn tx_gating_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Write 1 to start tx global data output."]
    #[inline(always)]
    pub fn tx_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Write 1 to enable tx hardware data valid signal."]
    #[inline(always)]
    pub fn tx_hw_valid_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 25 - Write 0 to enable sampling data on the rising edge of tx clock. Write 0 to enable sampling data on the falling edge of tx clock."]
    #[inline(always)]
    pub fn tx_smp_edge_sel(&self) -> crate::BitReader<TX_SMP_EDGE_SEL> {
        <crate::BitReader<TX_SMP_EDGE_SEL>>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Write 0 to unpack bits from 1byte from MSB when data bus width is 4/2/1 bits. Write 0 to unpack bits from 1byte from LSB when data bus width is 4/2/1 bits."]
    #[inline(always)]
    pub fn tx_bit_unpack_order(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bits 27:29 - Tx data bus width selection. 100: bus width is 1 bit 011: bus width is 2 bits 010: bus width is 4 bits 001: bus width is 8 bits 000: bus width is 16 bits"]
    #[inline(always)]
    pub fn tx_bus_wid_sel(&self) -> crate::FieldReader<TX_BUS_WID_SEL> {
        <crate::FieldReader<TX_BUS_WID_SEL>>::new(((self.bits >> 27) & 7) as u8)
    }
    #[doc = "Bit 30 - Write 1 to enable soft reset of async fifo in tx module."]
    #[inline(always)]
    pub fn tx_fifo_srst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 2:17 - Configures tx sending data byte length."]
    #[inline(always)]
    pub fn tx_bytelen(&mut self) -> crate::FieldWriter<'_, TX_CFG0_SPEC, 16, u16> {
        <crate::FieldWriter<'_, TX_CFG0_SPEC, 16, u16>>::new(self, 2)
    }
    #[doc = "Bit 18 - Write 1 to enable output tx clock gating."]
    #[inline(always)]
    pub fn tx_gating_en(&mut self) -> crate::BitWriter<'_, TX_CFG0_SPEC> {
        <crate::BitWriter<'_, TX_CFG0_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Write 1 to start tx global data output."]
    #[inline(always)]
    pub fn tx_start(&mut self) -> crate::BitWriter<'_, TX_CFG0_SPEC> {
        <crate::BitWriter<'_, TX_CFG0_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Write 1 to enable tx hardware data valid signal."]
    #[inline(always)]
    pub fn tx_hw_valid_en(&mut self) -> crate::BitWriter<'_, TX_CFG0_SPEC> {
        <crate::BitWriter<'_, TX_CFG0_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 25 - Write 0 to enable sampling data on the rising edge of tx clock. Write 0 to enable sampling data on the falling edge of tx clock."]
    #[inline(always)]
    pub fn tx_smp_edge_sel(&mut self) -> crate::BitWriter<'_, TX_CFG0_SPEC, TX_SMP_EDGE_SEL> {
        <crate::BitWriter<'_, TX_CFG0_SPEC, TX_SMP_EDGE_SEL>>::new(self, 25)
    }
    #[doc = "Bit 26 - Write 0 to unpack bits from 1byte from MSB when data bus width is 4/2/1 bits. Write 0 to unpack bits from 1byte from LSB when data bus width is 4/2/1 bits."]
    #[inline(always)]
    pub fn tx_bit_unpack_order(&mut self) -> crate::BitWriter<'_, TX_CFG0_SPEC> {
        <crate::BitWriter<'_, TX_CFG0_SPEC>>::new(self, 26)
    }
    #[doc = "Bits 27:29 - Tx data bus width selection. 100: bus width is 1 bit 011: bus width is 2 bits 010: bus width is 4 bits 001: bus width is 8 bits 000: bus width is 16 bits"]
    #[inline(always)]
    pub fn tx_bus_wid_sel(&mut self) -> crate::FieldWriter<'_, TX_CFG0_SPEC, 3, TX_BUS_WID_SEL> {
        <crate::FieldWriter<'_, TX_CFG0_SPEC, 3, TX_BUS_WID_SEL>>::new(self, 27)
    }
    #[doc = "Bit 30 - Write 1 to enable soft reset of async fifo in tx module."]
    #[inline(always)]
    pub fn tx_fifo_srst(&mut self) -> crate::BitWriter<'_, TX_CFG0_SPEC> {
        <crate::BitWriter<'_, TX_CFG0_SPEC>>::new(self, 30)
    }
}
#[doc = "`TX_CFG0` register"]
pub struct TX_CFG0_SPEC;
unsafe impl crate::RegisterSpec for TX_CFG0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
