#[doc = "Register `HCTSIZ3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HCTSIZ3` writer"]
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
    #[doc = "Bits 0:15 - Transfer Size (XferSize) For an OUT, this field is the number of data bytes the host sends during the transfer. For an IN, this field is the buffer size that the application has Reserved for the transfer. The application is expected to program this field as an integer multiple of the maximum packet size for IN transactions (periodic and non-periodic). The width of this counter is specified as Width of Transfer Size Counters during coreConsultant configuration (parameter OTG_TRANS_COUNT_WIDTH)."]
    #[inline(always)]
    pub fn xfersize(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 19:25 - Packet Count (PktCnt) This field is programmed by the application with the expected number of packets to be transmitted (OUT) or received (IN). The host decrements this count on every successful transmission or reception of an OUT/IN packet. Once this count reaches zero, the application is interrupted to indicate normal completion. The width of this counter is specified as Width of Packet Counters during coreConsultant configuration (parameter OTG_PACKET_COUNT_WIDTH)."]
    #[inline(always)]
    pub fn pktcnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 0x7f) as u8)
    }
    #[doc = "Bits 29:30 - PID (Pid) The application programs this field with the type of PID to use for the initial transaction. The host maintains this field for the rest of the transfer. - 2'b00: DATA0 - 2'b01: DATA2 - 2'b10: DATA1 - 2'b11: MDATA (non-control)/SETUP (control)"]
    #[inline(always)]
    pub fn pid(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 3) as u8)
    }
    #[doc = "Bit 31 - Do Ping (DoPng) This bit is used only for OUT transfers. Setting this field to 1 directs the host to do PING protocol. Note: Do not set this bit for IN transfers. If this bit is set for for IN transfers it disables the channel."]
    #[inline(always)]
    pub fn dopng(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:15 - Transfer Size (XferSize) For an OUT, this field is the number of data bytes the host sends during the transfer. For an IN, this field is the buffer size that the application has Reserved for the transfer. The application is expected to program this field as an integer multiple of the maximum packet size for IN transactions (periodic and non-periodic). The width of this counter is specified as Width of Transfer Size Counters during coreConsultant configuration (parameter OTG_TRANS_COUNT_WIDTH)."]
    #[inline(always)]
    pub fn xfersize(&mut self) -> crate::FieldWriter<'_, HCTSIZ3_SPEC, 16, u16> {
        <crate::FieldWriter<'_, HCTSIZ3_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 19:25 - Packet Count (PktCnt) This field is programmed by the application with the expected number of packets to be transmitted (OUT) or received (IN). The host decrements this count on every successful transmission or reception of an OUT/IN packet. Once this count reaches zero, the application is interrupted to indicate normal completion. The width of this counter is specified as Width of Packet Counters during coreConsultant configuration (parameter OTG_PACKET_COUNT_WIDTH)."]
    #[inline(always)]
    pub fn pktcnt(&mut self) -> crate::FieldWriter<'_, HCTSIZ3_SPEC, 7> {
        <crate::FieldWriter<'_, HCTSIZ3_SPEC, 7>>::new(self, 19)
    }
    #[doc = "Bits 29:30 - PID (Pid) The application programs this field with the type of PID to use for the initial transaction. The host maintains this field for the rest of the transfer. - 2'b00: DATA0 - 2'b01: DATA2 - 2'b10: DATA1 - 2'b11: MDATA (non-control)/SETUP (control)"]
    #[inline(always)]
    pub fn pid(&mut self) -> crate::FieldWriter<'_, HCTSIZ3_SPEC, 2> {
        <crate::FieldWriter<'_, HCTSIZ3_SPEC, 2>>::new(self, 29)
    }
    #[doc = "Bit 31 - Do Ping (DoPng) This bit is used only for OUT transfers. Setting this field to 1 directs the host to do PING protocol. Note: Do not set this bit for IN transfers. If this bit is set for for IN transfers it disables the channel."]
    #[inline(always)]
    pub fn dopng(&mut self) -> crate::BitWriter<'_, HCTSIZ3_SPEC> {
        <crate::BitWriter<'_, HCTSIZ3_SPEC>>::new(self, 31)
    }
}
#[doc = "`HCTSIZ3` register"]
pub struct HCTSIZ3_SPEC;
unsafe impl crate::RegisterSpec for HCTSIZ3_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
