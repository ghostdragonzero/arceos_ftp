use core::ptr::NonNull;
use tock_registers::{
    interfaces::{Readable, Writeable},
    register_structs,
    registers::{ReadWrite},
};

register_structs! {
    /// SPI registers mapping
    SPIRegs {
        (0x00 => ctrl_r0: ReadWrite<u32>),      // 控制寄存器0
        (0x04 => ctrl_r1: ReadWrite<u32>),      // 控制寄存器1
        (0x08 => ssienr: ReadWrite<u32>),       // SPI使能
        (0x0C => mwcr: ReadWrite<u32>),         // Microwire控制
        (0x10 => ser: ReadWrite<u32>),          // 从机选择
        (0x14 => baudr: ReadWrite<u32>),        // 波特率
        (0x18 => txftlr: ReadWrite<u32>),       // 发送FIFO阈值
        (0x1C => rxftlr: ReadWrite<u32>),       // 接收FIFO阈值
        (0x20 => txflr: ReadWrite<u32>),        // 发送FIFO等级
        (0x24 => rxflr: ReadWrite<u32>),        // 接收FIFO等级
        (0x28 => sr: ReadWrite<u32>),           // 状态寄存器
        (0x2C => imr: ReadWrite<u32>),          // 中断屏蔽
        (0x30 => isr: ReadWrite<u32>),          // IRQ状态
        (0x34 => risr: ReadWrite<u32>),         // 原始中断状态
        (0x38 => txoicr: ReadWrite<u32>),       // TX FIFO溢出清除
        (0x3C => rxoicr: ReadWrite<u32>),       // RX FIFO溢出清除
        (0x40 => rxuicr: ReadWrite<u32>),       // TX FIFO下溢清除
        (0x44 => msti_cr: ReadWrite<u32>),      // 多从机中断清除
        (0x48 => icr: ReadWrite<u32>),          // 中断清除
        (0x4C => dma_cr: ReadWrite<u32>),       // DMA控制
        (0x50 => dma_tdlr: ReadWrite<u32>),     // DMA TX数据等级
        (0x54 => dma_rdlr: ReadWrite<u32>),     // DMA RX数据等级
        (0x58 => idr: ReadWrite<u32>),          // 识别寄存器
        (0x5C => _reserved0),                   // 0x5C ~ 0x5F 保留
        (0x60 => dr: ReadWrite<u32>),           // 数据寄存器
        (0x64 => _reserved1),                   // 0x64 ~ 0xFB 保留
        (0xFC => rx_sample_dly: ReadWrite<u32>),// RX数据延迟
        (0x100 => cs: ReadWrite<u32>),          // 片选
        (0x104 => @END),
    }
}

/// SPI驱动结构体
pub struct SPI {
    base: NonNull<SPIRegs>,
}

unsafe impl Send for SPI {}
unsafe impl Sync for SPI {}

impl SPI {
    /// 创建SPI实例
    pub const fn new(base: *mut u8) -> Self {
        Self {
            base: NonNull::new(base).unwrap().cast(),
        }
    }

    const fn regs(&self) -> &SPIRegs {
        unsafe { self.base.as_ref() }
    }

    /// 初始化SPI
    pub fn init(&mut self, baude_rate: u32, test_mode:bool) {
        info!("SPI0 disable en");
        self.regs().ssienr.set(0);

                // 设置波特率
        let new = 50 / baude_rate as u32;
        info!("SPI0 set baud rate: {:#}", new);
        self.regs().baudr.set(new); // 可根据实际需要设置

        // 配置数据长度、帧格式、测试模式
        let mut ctrl_r0: u32 = 0;
        // 数据长度: 8位 (DFS=7)
        //ctrl_r0 |= 0x7;
        // 帧格式: 标准SPI (FRF=0)
        //ctrl_r0 |= 0 << 4;
        // 测试模式: 正常模式(0) 或短接测试(1)
        if test_mode {
            ctrl_r0 |= 1 << 11; // FSPIM_CTRL_R0_SLV_SRL(FSPIM_SRL_TEST)
        } else {
            ctrl_r0 |= 0 << 11; // FSPIM_CTRL_R0_SLV_SRL(FSPIM_SRL_NORAML)
        }
        /* 
        // 时钟相位/极性
        let cpha = 0; // 0或1
        let cpol = 0; // 0或1
        ctrl_r0 |= (cpha & 0x1) << 6;
        ctrl_r0 |= (cpol & 0x1) << 7;
        // 传输模式: RX_TX(0)
        ctrl_r0 |= 0 << 8;
*/
        self.regs().ctrl_r0.set(ctrl_r0);

        // 设置控制寄存器1（一般为0，除非需要连续接收）
        //self.regs().ctrl_r1.set(0);

        // 禁用slave输出
        // 这里假设主模式，不需要特殊处理

        // 屏蔽所有中断
        //self.regs().imr.set(0);

        // 选择片选信号（默认选第0个从设备）
        self.regs().ser.set(1);

        // 禁用DMA
        //self.regs().dma_cr.set(0);

        // 设置FIFO阈值
        //self.regs().rxftlr.set(0);
        //self.regs().txftlr.set(0);

        // 设置DMA等级
        //self.regs().dma_rdlr.set(0);
        //self.regs().dma_tdlr.set(0);



        // RX采样延迟
        //self.regs().rx_sample_dly.set(0);

        // 使能SPI
        info!("SPI0 enable en");
        self.regs().ssienr.set(1);
    }

    /// 发送一个字节
    pub fn send(&mut self, data: u8) {
        info!("SPI0 start send {:#}", data);
        let mut cnt = 0;
        while (self.regs().sr.get() & (1 << 2)) != 0 {
            cnt += 1;
            if cnt % 1000000 == 0 {
                info!(
                    "SPI0 send wait: sr={:#x} ssienr={:#x} ctrl_r0={:#x}",
                    self.regs().sr.get(),
                    self.regs().ssienr.get(),
                    self.regs().ctrl_r0.get()
                );
            }
        }
        self.regs().dr.set(data as u32);
        info!("SPI0 end  != send {:#}", data);
    }

    /// 接收一个字节
    pub fn recv(&mut self) -> u8 {
        info!("SPI0 start recv");
        let mut cnt = 0;
        while self.regs().sr.get() & (1 << 3) == 0 {
            cnt += 1;
            if cnt % 1000000 == 0 {
                info!(
                    "SPI0 recv wait: sr={:#x} ssienr={:#x} ctrl_r0={:#x}",
                    self.regs().sr.get(),
                    self.regs().ssienr.get(),
                    self.regs().ctrl_r0.get()
                );
            }
        }
        let val = self.regs().dr.get() as u8;
        info!("test SPI0 end recv {:#}", val);
        val
    }

    /// 发送并接收一个字节（全双工）
    pub fn transfer(&mut self, data: u8) -> u8 {
        self.send(data);
        self.recv()
    }
}

// 示例初始化和收发
use kspin::SpinNoIrq;
use memory_addr::PhysAddr;
use crate::mem::phys_to_virt;

const SPI_BASE: PhysAddr = pa!(axconfig::devices::SPI0_PADDR);

pub static SPI0: SpinNoIrq<SPI> =
    SpinNoIrq::new(SPI::new(phys_to_virt(SPI_BASE).as_mut_ptr()));

pub fn spi_init(baude_rate:u32, test_mode:bool) {
    info!("SPI0 start initialized");
    SPI0.lock().init(baude_rate, test_mode);
    info!("SPI0 initialized");
}

/// 测试收发
pub fn spi_test() {
    let mut spi = SPI0.lock();
    for data in [0x55, 0xAA, 0xFF, 0x00] {
        spi.send(data);
        let recv = spi.recv();
        info!("SPI loopback: send={:#x}, recv={:#x}", data, recv);
    }
}