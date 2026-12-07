#[doc = "Register `TX_STATE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TX_STATE` writer"]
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
    #[doc = "Bit 0 - represents the bitscrambler tx core in halt mode"]
    #[inline(always)]
    pub fn tx_in_idle(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - represents the bitscrambler tx core in run mode"]
    #[inline(always)]
    pub fn tx_in_run(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - represents the bitscrambler tx core in wait mode to wait write back done"]
    #[inline(always)]
    pub fn tx_in_wait(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - represents the bitscrambler tx core in pause mode"]
    #[inline(always)]
    pub fn tx_in_pause(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - represents the bitscrambler tx fifo in empty state"]
    #[inline(always)]
    pub fn tx_fifo_empty(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - represents the crc calculate result of bitscrambler tx path is ready"]
    #[inline(always)]
    pub fn tx_crc_rdy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 16:29 - represents the bytes numbers of bitscrambler tx core when get EOF"]
    #[inline(always)]
    pub fn tx_eof_get_cnt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x3fff) as u16)
    }
    #[doc = "Bit 30 - represents the some EOFs will be lost for bitscrambler tx core"]
    #[inline(always)]
    pub fn tx_eof_overload(&self) -> crate::BitReader {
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
    #[doc = "Bit 31 - write this bit to clear reg_bitscrambler_tx_eof_overload and reg_bitscrambler_tx_eof_get_cnt registers"]
    #[inline(always)]
    pub fn tx_eof_trace_clr(&mut self) -> crate::BitWriter<'_, TX_STATE_SPEC> {
        <crate::BitWriter<'_, TX_STATE_SPEC>>::new(self, 31)
    }
}
#[doc = "`TX_STATE` register"]
pub struct TX_STATE_SPEC;
unsafe impl crate::RegisterSpec for TX_STATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x11;
}
