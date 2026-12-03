#[doc = "Register `GNPTXSTS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:15 - Non-periodic TxFIFO Space Avail (NPTxFSpcAvail) Indicates the amount of free space available in the Non-periodic TxFIFO. Values are in terms of 32-bit words. - 16'h0: Non-periodic TxFIFO is full - 16'h1: 1 word available - 16'h2: 2 words available - 16'hn: n words available (where 0 <= n <= 32,768) - 16'h8000: 32,768 words available - Others: Reserved Reset: Configurable"]
    #[inline(always)]
    pub fn nptxfspcavail(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:23 - Non-periodic Transmit Request Queue Space Available (NPTxQSpcAvail) Indicates the amount of free space available in the Non-periodic Transmit Request Queue. This queue holds both IN and OUT requests in Host mode. Device mode has only IN requests. - 8'h0: Non-periodic Transmit Request Queue is full - 8'h1: 1 location available - 8'h2: 2 locations available - n: n locations available (0 <= n <= 8) - Others: Reserved Reset: Configurable"]
    #[inline(always)]
    pub fn nptxqspcavail(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:30 - Top of the Non-periodic Transmit Request Queue (NPTxQTop) Entry in the Non-periodic Tx Request Queue that is currently being processed by the MAC. - Bits \\[30:27\\]: Channel/endpoint number - Bits \\[26:25\\]: - 2'b00: IN/OUT token -- 2'b01: Zero-length transmit packet (device IN/host OUT) -- 2'b10: PING/CSPLIT token -- 2'b11: Channel halt command - Bit \\[24\\]: Terminate (last Entry for selected channel/endpoint) Reset: 7'h0"]
    #[inline(always)]
    pub fn nptxqtop(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x7f) as u8)
    }
}
#[doc = "`GNPTXSTS` register"]
pub struct GNPTXSTS_SPEC;
unsafe impl crate::RegisterSpec for GNPTXSTS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x0004_0100;
}
