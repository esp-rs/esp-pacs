#[doc = "Register `RX_CFG0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RX_CFG0` writer"]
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
    #[doc = "Bit 0 - Write 0 to select eof generated manchnism by configured data byte length. Write 1 to select eof generated manchnism by external enable signal."]
    #[inline(always)]
    pub fn rx_eof_gen_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Write 1 to start rx global data sampling."]
    #[inline(always)]
    pub fn rx_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:17 - Configures rx receieved data byte length."]
    #[inline(always)]
    pub fn rx_data_bytelen(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 2) & 0xffff) as u16)
    }
    #[doc = "Bit 18 - Write 1 to enable software data sampling."]
    #[inline(always)]
    pub fn rx_sw_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bits 19:22 - Pulse submode selection. 0000: positive pulse start(data bit included) && positive pulse end(data bit included) 0001: positive pulse start(data bit included) && positive pulse end (data bit excluded) 0010: positive pulse start(data bit excluded) && positive pulse end (data bit included) 0011: positive pulse start(data bit excluded) && positive pulse end (data bit excluded) 0100: positive pulse start(data bit included) && length end 0101: positive pulse start(data bit excluded) && length end 0110: negative pulse start(data bit included) && negative pulse end(data bit included) 0111: negative pulse start(data bit included) && negative pulse end (data bit excluded) 1000: negative pulse start(data bit excluded) && negative pulse end (data bit included) 1001: negative pulse start(data bit excluded) && negative pulse end (data bit excluded) 1010: negative pulse start(data bit included) && length end 1011: negative pulse start(data bit excluded) && length end"]
    #[inline(always)]
    pub fn rx_pulse_submode_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 0x0f) as u8)
    }
    #[doc = "Bit 23 - Write 0 to sample data at high level of external enable signal. Write 1 to sample data at low level of external enable signal."]
    #[inline(always)]
    pub fn rx_level_submode_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:25 - Rx data sampling mode selection. 000: external level enable mode 001: external pulse enable mode 010: internal software enable mode"]
    #[inline(always)]
    pub fn rx_smp_mode_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bit 26 - Write 0 to enable sampling data on the rising edge of rx clock. Write 0 to enable sampling data on the falling edge of rx clock."]
    #[inline(always)]
    pub fn rx_clk_edge_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Write 0 to pack bits into 1byte from MSB when data bus width is 4/2/1 bits. Write 0 to pack bits into 1byte from LSB when data bus width is 4/2/1 bits."]
    #[inline(always)]
    pub fn rx_bit_pack_order(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bits 28:30 - Rx data bus width selection. 100: bus width is 1 bit 011: bus width is 2 bits 010: bus width is 4 bits 001: bus width is 8 bits 000: bus width is 16 bits"]
    #[inline(always)]
    pub fn rx_bus_wid_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 7) as u8)
    }
    #[doc = "Bit 31 - Write 1 to enable soft reset of async fifo in rx module."]
    #[inline(always)]
    pub fn rx_fifo_srst(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Write 0 to select eof generated manchnism by configured data byte length. Write 1 to select eof generated manchnism by external enable signal."]
    #[inline(always)]
    pub fn rx_eof_gen_sel(&mut self) -> crate::BitWriter<'_, RX_CFG0_SPEC> {
        <crate::BitWriter<'_, RX_CFG0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Write 1 to start rx global data sampling."]
    #[inline(always)]
    pub fn rx_start(&mut self) -> crate::BitWriter<'_, RX_CFG0_SPEC> {
        <crate::BitWriter<'_, RX_CFG0_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:17 - Configures rx receieved data byte length."]
    #[inline(always)]
    pub fn rx_data_bytelen(&mut self) -> crate::FieldWriter<'_, RX_CFG0_SPEC, 16, u16> {
        <crate::FieldWriter<'_, RX_CFG0_SPEC, 16, u16>>::new(self, 2)
    }
    #[doc = "Bit 18 - Write 1 to enable software data sampling."]
    #[inline(always)]
    pub fn rx_sw_en(&mut self) -> crate::BitWriter<'_, RX_CFG0_SPEC> {
        <crate::BitWriter<'_, RX_CFG0_SPEC>>::new(self, 18)
    }
    #[doc = "Bits 19:22 - Pulse submode selection. 0000: positive pulse start(data bit included) && positive pulse end(data bit included) 0001: positive pulse start(data bit included) && positive pulse end (data bit excluded) 0010: positive pulse start(data bit excluded) && positive pulse end (data bit included) 0011: positive pulse start(data bit excluded) && positive pulse end (data bit excluded) 0100: positive pulse start(data bit included) && length end 0101: positive pulse start(data bit excluded) && length end 0110: negative pulse start(data bit included) && negative pulse end(data bit included) 0111: negative pulse start(data bit included) && negative pulse end (data bit excluded) 1000: negative pulse start(data bit excluded) && negative pulse end (data bit included) 1001: negative pulse start(data bit excluded) && negative pulse end (data bit excluded) 1010: negative pulse start(data bit included) && length end 1011: negative pulse start(data bit excluded) && length end"]
    #[inline(always)]
    pub fn rx_pulse_submode_sel(&mut self) -> crate::FieldWriter<'_, RX_CFG0_SPEC, 4> {
        <crate::FieldWriter<'_, RX_CFG0_SPEC, 4>>::new(self, 19)
    }
    #[doc = "Bit 23 - Write 0 to sample data at high level of external enable signal. Write 1 to sample data at low level of external enable signal."]
    #[inline(always)]
    pub fn rx_level_submode_sel(&mut self) -> crate::BitWriter<'_, RX_CFG0_SPEC> {
        <crate::BitWriter<'_, RX_CFG0_SPEC>>::new(self, 23)
    }
    #[doc = "Bits 24:25 - Rx data sampling mode selection. 000: external level enable mode 001: external pulse enable mode 010: internal software enable mode"]
    #[inline(always)]
    pub fn rx_smp_mode_sel(&mut self) -> crate::FieldWriter<'_, RX_CFG0_SPEC, 2> {
        <crate::FieldWriter<'_, RX_CFG0_SPEC, 2>>::new(self, 24)
    }
    #[doc = "Bit 26 - Write 0 to enable sampling data on the rising edge of rx clock. Write 0 to enable sampling data on the falling edge of rx clock."]
    #[inline(always)]
    pub fn rx_clk_edge_sel(&mut self) -> crate::BitWriter<'_, RX_CFG0_SPEC> {
        <crate::BitWriter<'_, RX_CFG0_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Write 0 to pack bits into 1byte from MSB when data bus width is 4/2/1 bits. Write 0 to pack bits into 1byte from LSB when data bus width is 4/2/1 bits."]
    #[inline(always)]
    pub fn rx_bit_pack_order(&mut self) -> crate::BitWriter<'_, RX_CFG0_SPEC> {
        <crate::BitWriter<'_, RX_CFG0_SPEC>>::new(self, 27)
    }
    #[doc = "Bits 28:30 - Rx data bus width selection. 100: bus width is 1 bit 011: bus width is 2 bits 010: bus width is 4 bits 001: bus width is 8 bits 000: bus width is 16 bits"]
    #[inline(always)]
    pub fn rx_bus_wid_sel(&mut self) -> crate::FieldWriter<'_, RX_CFG0_SPEC, 3> {
        <crate::FieldWriter<'_, RX_CFG0_SPEC, 3>>::new(self, 28)
    }
    #[doc = "Bit 31 - Write 1 to enable soft reset of async fifo in rx module."]
    #[inline(always)]
    pub fn rx_fifo_srst(&mut self) -> crate::BitWriter<'_, RX_CFG0_SPEC> {
        <crate::BitWriter<'_, RX_CFG0_SPEC>>::new(self, 31)
    }
}
#[doc = "`RX_CFG0` register"]
pub struct RX_CFG0_SPEC;
unsafe impl crate::RegisterSpec for RX_CFG0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
