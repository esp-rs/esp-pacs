#[doc = "Register `FIFOTH` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FIFOTH` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Burst size of multiple transaction, should be programmed same as DMA controller multiple-transaction-size SDHOST_SRC/DEST_MSIZE. 000: 1-byte transfer; 001: 4-byte transfer; 010: 8-byte transfer; 011: 16-byte transfer; 100: 32-byte transfer; 101: 64-byte transfer; 110: 128-byte transfer; 111: 256-byte transfer.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BURST_SIZE {
    #[doc = "0: 1-byte transfer."]
    Bytes1   = 0,
    #[doc = "1: 4-byte transfer."]
    Bytes4   = 1,
    #[doc = "2: 8-byte transfer."]
    Bytes8   = 2,
    #[doc = "3: 16-byte transfer."]
    Bytes16  = 3,
    #[doc = "4: 32-byte transfer."]
    Bytes32  = 4,
    #[doc = "5: 64-byte transfer."]
    Bytes64  = 5,
    #[doc = "6: 128-byte transfer."]
    Bytes128 = 6,
    #[doc = "7: 256-byte transfer."]
    Bytes256 = 7,
}
impl From<BURST_SIZE> for u8 {
    #[inline(always)]
    fn from(variant: BURST_SIZE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for BURST_SIZE {
    type Ux = u8;
}
impl crate::IsEnum for BURST_SIZE {}
impl crate::FieldReader<BURST_SIZE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> BURST_SIZE {
        match self.bits {
            0 => BURST_SIZE::Bytes1,
            1 => BURST_SIZE::Bytes4,
            2 => BURST_SIZE::Bytes8,
            3 => BURST_SIZE::Bytes16,
            4 => BURST_SIZE::Bytes32,
            5 => BURST_SIZE::Bytes64,
            6 => BURST_SIZE::Bytes128,
            7 => BURST_SIZE::Bytes256,
            _ => unreachable!(),
        }
    }
    #[doc = "1-byte transfer."]
    #[inline(always)]
    pub fn is_bytes1(&self) -> bool {
        *self == BURST_SIZE::Bytes1
    }
    #[doc = "4-byte transfer."]
    #[inline(always)]
    pub fn is_bytes4(&self) -> bool {
        *self == BURST_SIZE::Bytes4
    }
    #[doc = "8-byte transfer."]
    #[inline(always)]
    pub fn is_bytes8(&self) -> bool {
        *self == BURST_SIZE::Bytes8
    }
    #[doc = "16-byte transfer."]
    #[inline(always)]
    pub fn is_bytes16(&self) -> bool {
        *self == BURST_SIZE::Bytes16
    }
    #[doc = "32-byte transfer."]
    #[inline(always)]
    pub fn is_bytes32(&self) -> bool {
        *self == BURST_SIZE::Bytes32
    }
    #[doc = "64-byte transfer."]
    #[inline(always)]
    pub fn is_bytes64(&self) -> bool {
        *self == BURST_SIZE::Bytes64
    }
    #[doc = "128-byte transfer."]
    #[inline(always)]
    pub fn is_bytes128(&self) -> bool {
        *self == BURST_SIZE::Bytes128
    }
    #[doc = "256-byte transfer."]
    #[inline(always)]
    pub fn is_bytes256(&self) -> bool {
        *self == BURST_SIZE::Bytes256
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, BURST_SIZE, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "1-byte transfer."]
    #[inline(always)]
    pub fn bytes1(self) -> &'a mut REG::W {
        self.variant(BURST_SIZE::Bytes1)
    }
    #[doc = "4-byte transfer."]
    #[inline(always)]
    pub fn bytes4(self) -> &'a mut REG::W {
        self.variant(BURST_SIZE::Bytes4)
    }
    #[doc = "8-byte transfer."]
    #[inline(always)]
    pub fn bytes8(self) -> &'a mut REG::W {
        self.variant(BURST_SIZE::Bytes8)
    }
    #[doc = "16-byte transfer."]
    #[inline(always)]
    pub fn bytes16(self) -> &'a mut REG::W {
        self.variant(BURST_SIZE::Bytes16)
    }
    #[doc = "32-byte transfer."]
    #[inline(always)]
    pub fn bytes32(self) -> &'a mut REG::W {
        self.variant(BURST_SIZE::Bytes32)
    }
    #[doc = "64-byte transfer."]
    #[inline(always)]
    pub fn bytes64(self) -> &'a mut REG::W {
        self.variant(BURST_SIZE::Bytes64)
    }
    #[doc = "128-byte transfer."]
    #[inline(always)]
    pub fn bytes128(self) -> &'a mut REG::W {
        self.variant(BURST_SIZE::Bytes128)
    }
    #[doc = "256-byte transfer."]
    #[inline(always)]
    pub fn bytes256(self) -> &'a mut REG::W {
        self.variant(BURST_SIZE::Bytes256)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:11 - FIFO threshold watermark level when transmitting data to card. When FIFO data count is less than or equal to this number, DMA/FIFO request is raised. If Interrupt is enabled, then interrupt occurs. During end of packet, request or interrupt is generated, regardless of threshold programming.In non-DMA mode, when transmit FIFO threshold (TXDR) interrupt is enabled, then interrupt is generated instead of DMA request. During end of packet, on last interrupt, host is responsible for filling FIFO with only required remaining bytes (not before FIFO is full or after CIU completes data transfers, because FIFO may not be empty). In DMA mode, at end of packet, if last transfer is less than burst size, DMA controller does single cycles until required bytes are transferred."]
    #[inline(always)]
    pub fn tx_wmark(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 16:26 - FIFO threshold watermark level when receiving data to card.When FIFO data count reaches greater than this number , DMA/FIFO request is raised. During end of packet, request is generated regardless of threshold programming in order to complete any remaining data.In non-DMA mode, when receiver FIFO threshold (RXDR) interrupt is enabled, then interrupt is generated instead of DMA request.During end of packet, interrupt is not generated if threshold programming is larger than any remaining data. It is responsibility of host to read remaining bytes on seeing Data Transfer Done interrupt.In DMA mode, at end of packet, even if remaining bytes are less than threshold, DMA request does single transfers to flush out any remaining bytes before Data Transfer Done interrupt is set."]
    #[inline(always)]
    pub fn rx_wmark(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x07ff) as u16)
    }
    #[doc = "Bits 28:30 - Burst size of multiple transaction, should be programmed same as DMA controller multiple-transaction-size SDHOST_SRC/DEST_MSIZE. 000: 1-byte transfer; 001: 4-byte transfer; 010: 8-byte transfer; 011: 16-byte transfer; 100: 32-byte transfer; 101: 64-byte transfer; 110: 128-byte transfer; 111: 256-byte transfer."]
    #[inline(always)]
    pub fn dma_multiple_transaction_size(&self) -> crate::FieldReader<BURST_SIZE> {
        <crate::FieldReader<BURST_SIZE>>::new(((self.bits >> 28) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:11 - FIFO threshold watermark level when transmitting data to card. When FIFO data count is less than or equal to this number, DMA/FIFO request is raised. If Interrupt is enabled, then interrupt occurs. During end of packet, request or interrupt is generated, regardless of threshold programming.In non-DMA mode, when transmit FIFO threshold (TXDR) interrupt is enabled, then interrupt is generated instead of DMA request. During end of packet, on last interrupt, host is responsible for filling FIFO with only required remaining bytes (not before FIFO is full or after CIU completes data transfers, because FIFO may not be empty). In DMA mode, at end of packet, if last transfer is less than burst size, DMA controller does single cycles until required bytes are transferred."]
    #[inline(always)]
    pub fn tx_wmark(&mut self) -> crate::FieldWriter<'_, FIFOTH_SPEC, 12, u16> {
        <crate::FieldWriter<'_, FIFOTH_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:26 - FIFO threshold watermark level when receiving data to card.When FIFO data count reaches greater than this number , DMA/FIFO request is raised. During end of packet, request is generated regardless of threshold programming in order to complete any remaining data.In non-DMA mode, when receiver FIFO threshold (RXDR) interrupt is enabled, then interrupt is generated instead of DMA request.During end of packet, interrupt is not generated if threshold programming is larger than any remaining data. It is responsibility of host to read remaining bytes on seeing Data Transfer Done interrupt.In DMA mode, at end of packet, even if remaining bytes are less than threshold, DMA request does single transfers to flush out any remaining bytes before Data Transfer Done interrupt is set."]
    #[inline(always)]
    pub fn rx_wmark(&mut self) -> crate::FieldWriter<'_, FIFOTH_SPEC, 11, u16> {
        <crate::FieldWriter<'_, FIFOTH_SPEC, 11, u16>>::new(self, 16)
    }
    #[doc = "Bits 28:30 - Burst size of multiple transaction, should be programmed same as DMA controller multiple-transaction-size SDHOST_SRC/DEST_MSIZE. 000: 1-byte transfer; 001: 4-byte transfer; 010: 8-byte transfer; 011: 16-byte transfer; 100: 32-byte transfer; 101: 64-byte transfer; 110: 128-byte transfer; 111: 256-byte transfer."]
    #[inline(always)]
    pub fn dma_multiple_transaction_size(
        &mut self,
    ) -> crate::FieldWriter<'_, FIFOTH_SPEC, 3, BURST_SIZE, crate::Safe> {
        <crate::FieldWriter<'_, FIFOTH_SPEC, 3, BURST_SIZE, crate::Safe>>::new(self, 28)
    }
}
#[doc = "`FIFOTH` register"]
pub struct FIFOTH_SPEC;
unsafe impl crate::RegisterSpec for FIFOTH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
